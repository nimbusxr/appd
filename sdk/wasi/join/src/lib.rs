//! Joins the WASI adapter (`sdk/wasi/adapter`) to a component's module.
//!
//! In: a module as a language's compiler made it, which may import from WASI, may want to be
//! set up once (`_initialize`) before it is used, and knows the five functions of `appd`. Out:
//! one module that imports from `appd` only, and exports `memory` and `appd_handle`, as every
//! component does. A host sees no difference, and needs to know nothing of this. One that would
//! like to may ask what of a system the component used: it exports `appd_used` as well.
//!
//! The two modules' types, functions, globals and data are put one after the other and
//! renumbered. There is one memory, the component's, which the host reads and writes: not every
//! browser runs a module that has two. What the adapter keeps is at the end of it, past what the
//! component is told there is. When the component asks for more, that is moved to the new end, and
//! the component gets what it would have got: as many pages as it asked for, right after those it
//! had, and empty. So it does not matter how a language's libraries hand out memory. What the
//! component asks of WASI and the adapter does not answer is answered "not permitted".
use std::collections::BTreeMap;
use wasm_encoder::reencode::{Error as Wrong, Reencode};
use wasm_encoder::{BlockType, CodeSection, ConstExpr, DataCountSection, DataSection, DataSegment, DataSegmentMode, ElementSection, EntityType, ExportKind, ExportSection, Function, FunctionSection, GlobalSection, GlobalType, ImportSection, Instruction, MemorySection, Module, StartSection, TableSection, TagSection, TypeSection, ValType};
use wasmparser::{DataKind, ExternalKind, FuncType, FunctionBody, Operator, Parser, Payload, TypeRef};

const WASI: [&str; 2] = ["wasi_snapshot_preview1", "wasi_unstable"];
const APPD: [&str; 5] = ["input_len", "input_read", "output", "call", "result_read"];
/// WASI's "not permitted" (ENOTCAPABLE).
const NOT_PERMITTED: i32 = 76;
/// How much memory there is in a page, as a power of two, and how many pages there can be.
const PAGE: i32 = 16;
const PAGES: u64 = 65536;

type Result<T> = std::result::Result<T, String>;
fn say<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

/// The parts of a module this needs to know before it can renumber them.
#[derive(Default)]
struct Parts<'a> {
    payloads: Vec<Payload<'a>>,
    types: Vec<Option<FuncType>>,
    /// Its imported functions: module, name, type.
    asks: Vec<(&'a str, &'a str, u32)>,
    /// The types of the functions it defines.
    functions: Vec<u32>,
    globals: u32,
    tables: u32,
    memories: u32,
    /// How many pages its memory begins with.
    pages: u64,
    data: u32,
    exports: BTreeMap<&'a str, (ExternalKind, u32)>,
}

fn parts(wasm: &[u8]) -> Result<Parts<'_>> {
    let mut p = Parts::default();
    for payload in Parser::new(0).parse_all(wasm) {
        let payload = payload.map_err(say)?;
        match &payload {
            Payload::Version { encoding, .. } if *encoding != wasmparser::Encoding::Module => return Err("this is a WebAssembly component of the component model: build a core module (wasip1)".into()),
            Payload::TypeSection(s) => {
                for group in s.clone() {
                    for ty in group.map_err(say)?.into_types() {
                        p.types.push(match ty.composite_type.inner {
                            wasmparser::CompositeInnerType::Func(f) => Some(f),
                            _ => None,
                        });
                    }
                }
            }
            Payload::ImportSection(s) => {
                for import in s.clone().into_imports() {
                    let import = import.map_err(say)?;
                    match import.ty {
                        TypeRef::Func(ty) => p.asks.push((import.module, import.name, ty)),
                        _ => return Err(format!("it imports {}.{}, which is not a function: a component brings its own memory and tables", import.module, import.name)),
                    }
                }
            }
            Payload::FunctionSection(s) => p.functions = s.clone().into_iter().collect::<std::result::Result<_, _>>().map_err(say)?,
            Payload::GlobalSection(s) => p.globals = s.count(),
            Payload::TableSection(s) => p.tables = s.count(),
            Payload::MemorySection(s) => {
                p.memories = s.count();
                for memory in s.clone() {
                    let memory = memory.map_err(say)?;
                    if memory.memory64 {
                        return Err("its memory is a 64-bit one: build it for wasm32".into());
                    }
                    p.pages = memory.initial;
                }
            }
            Payload::DataSection(s) => p.data = s.count(),
            Payload::ExportSection(s) => {
                for export in s.clone() {
                    let export = export.map_err(say)?;
                    p.exports.insert(export.name, (export.kind, export.index));
                }
            }
            _ => {}
        }
        p.payloads.push(payload);
    }
    Ok(p)
}

/// Does this module need joining? Not if it is a component as it is.
pub fn needs(wasm: &[u8]) -> Result<bool> {
    let p = parts(wasm)?;
    Ok(p.asks.iter().any(|(module, ..)| *module != "appd") || p.exports.contains_key("_initialize"))
}

/// How one of the two modules is renumbered.
struct Renumber {
    types: u32,
    /// What each imported function has become, and where its own begin.
    asks: Vec<u32>,
    functions: u32,
    globals: u32,
    data: u32,
}
impl Reencode for Renumber {
    type Error = std::convert::Infallible;
    fn type_index(&mut self, ty: u32) -> std::result::Result<u32, Wrong<Self::Error>> {
        Ok(self.types + ty)
    }
    fn function_index(&mut self, f: u32) -> std::result::Result<u32, Wrong<Self::Error>> {
        let own = f as usize;
        Ok(self.asks.get(own).copied().unwrap_or_else(|| self.functions + f - self.asks.len() as u32))
    }
    fn global_index(&mut self, g: u32) -> std::result::Result<u32, Wrong<Self::Error>> {
        Ok(self.globals + g)
    }
    fn data_index(&mut self, d: u32) -> std::result::Result<u32, Wrong<Self::Error>> {
        Ok(self.data + d)
    }
}

/// Where in the one memory what the adapter keeps is, and what goes with that.
struct Place {
    /// A global: the address where it begins, which is as much as the component is told there is.
    base: u32,
    /// How many pages it takes.
    pages: u64,
    /// The function the component asks for more memory.
    grow: u32,
}
impl Place {
    /// A function of the component. How much memory there is, is without the adapter's.
    fn of_component(&self, n: &mut Renumber, code: &mut CodeSection, body: &FunctionBody) -> Result<()> {
        let mut f = n.new_function_with_parsed_locals(body).map_err(say)?;
        let mut all = body.get_operators_reader().map_err(say)?;
        while !all.eof() {
            match all.read().map_err(say)? {
                Operator::MemorySize { .. } => f.instruction(&Instruction::GlobalGet(self.base)).instruction(&Instruction::I32Const(PAGE)).instruction(&Instruction::I32ShrU),
                Operator::MemoryGrow { .. } => f.instruction(&Instruction::Call(self.grow)),
                other => f.instruction(&n.instruction(other).map_err(say)?),
            };
        }
        code.function(&f);
        Ok(())
    }
    /// A function of the adapter: every address in it counts from where what it keeps begins.
    fn of_adapter(&self, n: &mut Renumber, code: &mut CodeSection, body: &FunctionBody, params: u32) -> Result<()> {
        let mut locals = Vec::new();
        for some in body.get_locals_reader().map_err(say)? {
            let (count, ty) = some.map_err(say)?;
            locals.push((count, n.val_type(ty).map_err(say)?));
        }
        // What is above an address on the stack is put here while the address is changed.
        let own = params + locals.iter().map(|(count, _)| count).sum::<u32>();
        let (first, second, long) = (own, own + 1, own + 2);
        locals.extend([(2, ValType::I32), (1, ValType::I64)]);
        let mut f = Function::new(locals);
        let mut all = body.get_operators_reader().map_err(say)?;
        while !all.eof() {
            let op = all.read().map_err(say)?;
            use Operator::*;
            let above: &[u32] = match &op {
                I32Load { .. } | I32Load8U { .. } | I32Load8S { .. } | I32Load16U { .. } | I32Load16S { .. } => &[],
                I64Load { .. } | I64Load8U { .. } | I64Load8S { .. } | I64Load16U { .. } | I64Load16S { .. } | I64Load32U { .. } | I64Load32S { .. } => &[],
                I32Store { .. } | I32Store8 { .. } | I32Store16 { .. } => &[first],
                I64Store { .. } | I64Store8 { .. } | I64Store16 { .. } | I64Store32 { .. } => &[long],
                MemoryCopy { .. } | MemoryFill { .. } => &[first, second],
                other => {
                    // Anything else that works on memory would work on the component's.
                    let said = format!("{other:?}");
                    if ["Load", "Store", "Memory", "Atomic", "Data"].iter().any(|what| said.contains(what)) {
                        return Err(format!("the adapter is not one: it does {said}"));
                    }
                    f.instruction(&n.instruction(op).map_err(say)?);
                    continue;
                }
            };
            for local in above {
                f.instruction(&Instruction::LocalSet(*local));
            }
            f.instruction(&Instruction::GlobalGet(self.base)).instruction(&Instruction::I32Add);
            for (i, local) in above.iter().rev().enumerate() {
                f.instruction(&Instruction::LocalGet(*local));
                // Copying is from an address as well.
                if i == 0 && matches!(op, MemoryCopy { .. }) {
                    f.instruction(&Instruction::GlobalGet(self.base)).instruction(&Instruction::I32Add);
                }
            }
            f.instruction(&n.instruction(op).map_err(say)?);
        }
        code.function(&f);
        Ok(())
    }
    /// More memory for the component: this many pages; how many it had, or -1.
    fn grown(&self) -> Function {
        let (more, had, size) = (0, 1, 2);
        let mut f = Function::new([(2, ValType::I32)]);
        for i in [
            Instruction::LocalGet(more), Instruction::MemoryGrow(0), Instruction::I32Const(-1), Instruction::I32Eq,
            Instruction::If(BlockType::Empty), Instruction::I32Const(-1), Instruction::Return, Instruction::End,
            Instruction::GlobalGet(self.base), Instruction::LocalSet(had),
            // What the adapter keeps goes to the new end...
            Instruction::LocalGet(had), Instruction::LocalGet(more), Instruction::I32Const(PAGE), Instruction::I32Shl, Instruction::LocalTee(size), Instruction::I32Add, Instruction::GlobalSet(self.base),
            Instruction::GlobalGet(self.base), Instruction::LocalGet(had), Instruction::I32Const((self.pages as i32) << PAGE), Instruction::MemoryCopy { src_mem: 0, dst_mem: 0 },
            // ...and where it was is empty, as new memory is.
            Instruction::LocalGet(had), Instruction::I32Const(0),
            Instruction::LocalGet(size), Instruction::I32Const((self.pages as i32) << PAGE), Instruction::LocalGet(size), Instruction::I32Const((self.pages as i32) << PAGE), Instruction::I32LtU, Instruction::Select,
            Instruction::MemoryFill(0),
            Instruction::LocalGet(had), Instruction::I32Const(PAGE), Instruction::I32ShrU, Instruction::End,
        ] {
            f.instruction(&i);
        }
        f
    }
}

pub fn join(component: &[u8], adapter: &[u8]) -> Result<Vec<u8>> {
    let (c, a) = (parts(component)?, parts(adapter)?);
    // It calls nothing through a table. (Its compiler gives it an empty one; that is left out.)
    if a.payloads.iter().any(|p| matches!(p, Payload::ElementSection(_))) || a.memories != 1 || a.exports.contains_key("_initialize") {
        return Err("the adapter is not one".into());
    }
    if c.memories != 1 || c.exports.get("memory") != Some(&(ExternalKind::Memory, 0)) {
        return Err("it does not export its memory as \"memory\"".into());
    }
    let nothing = |f: &FuncType| f.params().is_empty() && f.results().is_empty();
    let type_of = |p: &Parts, f: u32| -> Result<FuncType> {
        let ty = p.asks.get(f as usize).map(|(.., ty)| *ty).or_else(|| p.functions.get(f as usize - p.asks.len()).copied()).ok_or("it names a function it does not have")?;
        p.types.get(ty as usize).cloned().flatten().ok_or("a function of its has no type".into())
    };
    let entry = |name: &str, needed: bool| -> Result<Option<u32>> {
        match c.exports.get(name) {
            Some((ExternalKind::Func, f)) if nothing(&type_of(&c, *f)?) => Ok(Some(*f)),
            Some(_) => Err(format!("its {name} is not a function that takes nothing and returns nothing")),
            None if needed => Err(format!("it does not export {name}, the one function every component has")),
            None => Ok(None),
        }
    };
    let handle = entry("appd_handle", true)?.unwrap_or_default();
    let set_up = entry("_initialize", false)?;

    // What is asked of the host in the end: of the five, those that either of the two asks for.
    let mut host: Vec<(&str, u32)> = Vec::new();
    for (p, types) in [(&c, 0), (&a, c.types.len() as u32)] {
        for (module, name, ty) in &p.asks {
            if *module == "appd" {
                if !APPD.contains(name) {
                    return Err(format!("it imports appd.{name}, and there is none"));
                }
                if !host.iter().any(|(had, _)| had == name) {
                    host.push((name, types + ty));
                }
            }
        }
    }
    let on_host = |name: &str| host.iter().position(|(had, _)| *had == name).map(|i| i as u32);
    let (own, adapters) = (host.len() as u32, host.len() as u32 + c.functions.len() as u32);
    let in_adapter = |name: &str| a.exports.get(name).filter(|(kind, _)| *kind == ExternalKind::Func).map(|(_, f)| (*f, adapters + f - a.asks.len() as u32));
    let extra = adapters + a.functions.len() as u32;
    let (load, store, place, grow, wrapper) = (extra, extra + 1, extra + 2, extra + 3, extra + 4);
    let at = Place { base: c.globals + a.globals, pages: a.pages, grow };

    // Stubs: for what nobody answers. One for each such import, with its type.
    let mut stubs: Vec<(u32, bool)> = Vec::new();
    let mut asks = Vec::new();
    for (module, name, ty) in &c.asks {
        let wanted = c.types.get(*ty as usize).cloned().flatten().ok_or("an import of its has no type")?;
        let stub = |stubs: &mut Vec<(u32, bool)>, answers: bool| {
            stubs.push((*ty, answers));
            wrapper + stubs.len() as u32
        };
        asks.push(match (*module, *name) {
            ("appd", "call") => in_adapter("appd_call").ok_or("the adapter is not one")?.1,
            ("appd", "result_read") => in_adapter("appd_result_read").ok_or("the adapter is not one")?.1,
            ("appd", name) => on_host(name).ok_or("it imports what there is not")?,
            (module, name) if WASI.contains(&module) => match in_adapter(name) {
                Some((f, at)) if type_of(&a, f)? == wanted => at,
                _ => stub(&mut stubs, wanted.results() == [wasmparser::ValType::I32]),
            },
            // How AssemblyScript says that it gives up.
            ("env", "abort") => stub(&mut stubs, false),
            (module, name) => return Err(format!("it imports {module}.{name}: a component may ask for the appd functions, and for a system's (WASI preview 1)")),
        });
    }
    let time = c.asks.iter().any(|(m, n, _)| WASI.contains(m) && matches!(*n, "clock_time_get" | "poll_oneoff"));
    let random = c.asks.iter().any(|(m, n, _)| WASI.contains(m) && *n == "random_get");

    let mut one = Renumber { types: 0, asks, functions: own, globals: 0, data: 0 };
    let mut two = Renumber {
        types: c.types.len() as u32,
        asks: a.asks.iter().map(|(module, name, _)| match (*module, *name) {
            ("guest", "load") => Ok(load),
            ("guest", "store") => Ok(store),
            ("guest", "place") => Ok(place),
            ("appd", name) => on_host(name).ok_or("the adapter is not one".to_string()),
            _ => Err("the adapter is not one".to_string()),
        }).collect::<Result<_>>()?,
        functions: adapters, globals: c.globals, data: c.data,
    };

    let (mut types, mut imports, mut functions, mut tables, mut memories, mut tags) = (TypeSection::new(), ImportSection::new(), FunctionSection::new(), TableSection::new(), MemorySection::new(), TagSection::new());
    let (mut globals, mut exports, mut elements, mut code, mut data) = (GlobalSection::new(), ExportSection::new(), ElementSection::new(), CodeSection::new(), DataSection::new());
    let (mut start, mut counted, mut written) = (None, false, 0);
    for (p, n, first) in [(&c, &mut one, true), (&a, &mut two, false)] {
        for payload in &p.payloads {
            match payload {
                Payload::TypeSection(s) => n.parse_type_section(&mut types, s.clone()).map_err(say)?,
                Payload::FunctionSection(s) => n.parse_function_section(&mut functions, s.clone()).map_err(say)?,
                Payload::TableSection(s) if first => n.parse_table_section(&mut tables, s.clone()).map_err(say)?,
                Payload::MemorySection(s) if first => {
                    for memory in s.clone() {
                        let mut memory = n.memory_type(memory.map_err(say)?).map_err(say)?;
                        memory.minimum += at.pages;
                        memory.maximum = memory.maximum.map(|most| (most + at.pages).min(PAGES));
                        memories.memory(memory);
                    }
                }
                Payload::TagSection(s) => n.parse_tag_section(&mut tags, s.clone()).map_err(say)?,
                Payload::GlobalSection(s) => n.parse_global_section(&mut globals, s.clone()).map_err(say)?,
                Payload::ElementSection(s) if first => n.parse_element_section(&mut elements, s.clone()).map_err(say)?,
                Payload::DataCountSection { .. } => counted = true,
                Payload::DataSection(s) if first => n.parse_data_section(&mut data, s.clone()).map_err(say)?,
                Payload::DataSection(s) => {
                    for some in s.clone() {
                        let some = some.map_err(say)?;
                        let DataKind::Active { offset_expr, .. } = &some.kind else { return Err("the adapter is not one".into()) };
                        let Operator::I32Const { value } = offset_expr.get_operators_reader().read().map_err(say)? else { return Err("the adapter is not one".into()) };
                        let offset = ConstExpr::i32_const(((c.pages as u32) << PAGE).wrapping_add(value as u32) as i32);
                        data.segment(DataSegment { mode: DataSegmentMode::Active { memory_index: 0, offset: &offset }, data: some.data.iter().copied() });
                    }
                }
                Payload::StartSection { func, .. } if first => start = Some(n.function_index(*func).map_err(say)?),
                Payload::CodeSectionEntry(body) if first => at.of_component(n, &mut code, body)?,
                Payload::CodeSectionEntry(body) => {
                    let params = type_of(&a, a.asks.len() as u32 + written)?.params().len() as u32;
                    at.of_adapter(n, &mut code, body, params)?;
                    written += 1;
                }
                _ => {}
            }
        }
    }
    let before = (c.types.len() + a.types.len()) as u32;
    types.ty().function([ValType::I32; 3], []);
    types.ty().function([], []);
    types.ty().function([ValType::I32], [ValType::I32]);
    for (name, ty) in &host {
        imports.import("appd", name, EntityType::Function(*ty));
    }

    // From the component's part of the memory to the adapter's, back, and where in it something of
    // the adapter's is.
    let theirs = [Instruction::LocalGet(0)];
    let ours = |local| [Instruction::GlobalGet(at.base), Instruction::LocalGet(local), Instruction::I32Add];
    for (to, from) in [(&ours(1)[..], &theirs[..]), (&theirs[..], &ours(1)[..])] {
        functions.function(before);
        let mut f = Function::new([]);
        for i in to.iter().chain(from) {
            f.instruction(i);
        }
        f.instruction(&Instruction::LocalGet(2)).instruction(&Instruction::MemoryCopy { src_mem: 0, dst_mem: 0 }).instruction(&Instruction::End);
        code.function(&f);
    }
    functions.function(before + 2);
    let mut f = Function::new([]);
    for i in ours(0) {
        f.instruction(&i);
    }
    code.function(f.instruction(&Instruction::End));
    functions.function(before + 2);
    code.function(&at.grown());
    // And the component's one function.
    functions.function(before + 1);
    let ready = at.base + 1;
    globals.global(GlobalType { val_type: ValType::I32, mutable: true, shared: false }, &ConstExpr::i32_const(((c.pages as u32) << PAGE) as i32));
    globals.global(GlobalType { val_type: ValType::I32, mutable: true, shared: false }, &ConstExpr::i32_const(0));
    let mut f = Function::new([]);
    f.instruction(&Instruction::I32Const(time.into())).instruction(&Instruction::I32Const(random.into())).instruction(&Instruction::Call(in_adapter("begin").ok_or("the adapter is not one")?.1));
    if let Some(set_up) = set_up {
        f.instruction(&Instruction::GlobalGet(ready)).instruction(&Instruction::I32Eqz).instruction(&Instruction::If(BlockType::Empty));
        f.instruction(&Instruction::I32Const(1)).instruction(&Instruction::GlobalSet(ready)).instruction(&Instruction::Call(one.function_index(set_up).map_err(say)?)).instruction(&Instruction::End);
    }
    f.instruction(&Instruction::Call(one.function_index(handle).map_err(say)?)).instruction(&Instruction::Call(in_adapter("end").ok_or("the adapter is not one")?.1)).instruction(&Instruction::End);
    code.function(&f);
    for (ty, answers) in stubs {
        functions.function(ty);
        let mut f = Function::new([]);
        f.instruction(&if answers { Instruction::I32Const(NOT_PERMITTED) } else { Instruction::Unreachable }).instruction(&Instruction::End);
        code.function(&f);
    }
    exports.export("memory", ExportKind::Memory, 0);
    exports.export("appd_handle", ExportKind::Func, wrapper);
    exports.export("appd_used", ExportKind::Func, in_adapter("used").ok_or("the adapter is not one")?.1);

    let mut out = Module::new();
    out.section(&types).section(&imports).section(&functions);
    if c.tables > 0 {
        out.section(&tables);
    }
    out.section(&memories);
    if !tags.is_empty() {
        out.section(&tags);
    }
    out.section(&globals).section(&exports);
    if let Some(function_index) = start {
        out.section(&StartSection { function_index });
    }
    if !elements.is_empty() {
        out.section(&elements);
    }
    if counted {
        out.section(&DataCountSection { count: c.data + a.data });
    }
    out.section(&code).section(&data);
    Ok(out.finish())
}
