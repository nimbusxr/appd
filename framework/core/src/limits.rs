//! How much of the machine a component may take for one request (ADR 89).
//!
//! A host runs the components of many teams in one thread, and nothing around a component stops one
//! that never ends. So its code is made to count: where a function or a turn of a loop begins, what it
//! is about to do is taken off what the request has left, and below zero it traps. A longer stretch
//! that may be passed by, one arm of a `match` say, is taken off where it begins. What takes long in one
//! instruction, copying memory say, is counted by how much it is, or for more than one step. The code is
//! changed when it is loaded, here, the same way everywhere; what a team signed and what is stored and
//! sent stays as it was. An app on a device stops a component by the clock instead (framework/edge/src/machine.rs).
//!
//! What a function takes to begin is taken off by whoever calls it, with their own: some languages make
//! very many small functions, and counting in each made Kotlin half as fast. A function that is called by
//! reference, where nobody knows which it is, counts for itself, and so does one of every circle of
//! functions that call each other: nothing goes on for ever without being counted.
//!
//! The counter is a global that is no part of the component's own code, exported as [`LEFT`]: the host
//! fills it before each request, and takes off what it does for the component itself.
use std::collections::HashSet;

use appd_engine::Limits;
use wasm_encoder::reencode::{utils, Error, Reencode};
use wasm_encoder::{BlockType, CodeSection, ConstExpr, ExportKind, ExportSection, Function, GlobalSection, GlobalType, Instruction as I, MemoryType, Module, SectionId, TableType, ValType};
use wasmparser::{BinaryReaderError, CompositeInnerType, ElementItems, ExternalKind, FunctionBody, Operator as Op, Parser, Payload, StorageType, TypeRef, ValType as Holds};

/// How many tables a component may have, and how many entries each of them. Of memories it has one, which
/// is the one the host reads and writes: with a second it would have twice what it may.
pub const TABLES: u32 = 4;
pub const TABLE: u64 = 100_000;

/// A fingerprint of what is written here, and of all that the core is built with. What [`limited`] makes of a component's code
/// takes a hundred times as long to make as to read, so a host keeps it (framework/host/src/builds.ts): for as long as this is the
/// same.
pub const RULES: u64 = print(include_bytes!("../../../Cargo.lock"), print(include_bytes!("limits.rs"), 0xcbf2_9ce4_8422_2325));
/// FNV-1a.
const fn print(bytes: &[u8], mut so_far: u64) -> u64 {
    let mut at = 0;
    while at < bytes.len() {
        so_far = (so_far ^ bytes[at] as u64).wrapping_mul(0x100_0000_01b3);
        at += 1;
    }
    so_far
}

/// What is left of a request's steps.
pub const LEFT: &str = "$appd_left";
/// Not zero once it was refused more memory.
pub const FULL: &str = "$appd_full";

/// A function that calls nothing, repeats nothing and does no more than this is not counted as begun, only
/// for what it does. This is also what is counted for calling one by reference: a larger one counts for
/// itself.
const LIGHT: u64 = 48;
/// What it takes to begin a function or a turn of a loop, in instructions that only compute. With it a
/// step is about as long whatever a component does, a twenty-fifth of a nanosecond where this was
/// measured (ADR 89): a limit is there because others wait.
const BEGIN: u64 = 24;
/// How many bytes are copied, or cleared, in a step: 1 << 2.
const BYTES: i64 = 2;
/// A page of memory is 64 KB, to be cleared: 1 << 14 steps.
const PAGE: i64 = 14;
/// An entry of a table that is set or copied: 1 << 6 steps.
const ENTRY: i64 = 6;
/// A byte on the heap that the engine keeps for a component, where one in Kotlin has what it makes: 1 << 3
/// steps. That is more than it takes. No engine says how much of that heap is in use, so this is what
/// holds one request to a part of what an isolate may have: 250 MB, with the steps it has by itself.
const KEPT: i64 = 3;
/// What there is of anything on that heap besides what is in it, in bytes.
const HEAD: u64 = 16;
/// A function has so many locals for nothing. Those beyond are cleared one by one each time it begins.
const LOCALS: u64 = 100;
const LOCAL: u64 = 4;

/// What is known of a type: how many parameters a function has, or how many bytes there are in one of its
/// kind (an array: in each of its elements).
#[derive(Clone, Copy)]
enum Type {
    Takes(u32),
    Holds(u64),
}

struct Limited {
    types: Vec<Type>,
    /// How many globals the component has itself. Naming one past them would be naming the counter.
    globals: u32,
    memories: u32,
    tables: u32,
    pages: u64,
    /// How many functions come before the component's own.
    imported: u32,
    /// How many parameters each of its functions has, what each takes to begin where whoever calls it is
    /// to count that, and what is counted where in it.
    params: Vec<u32>,
    begins: Vec<Option<Begins>>,
    counts: Vec<Vec<Count>>,
    at: usize,
    /// The counter has its place among the globals.
    placed: bool,
}

/// What a function takes to begin, and whether that is all it takes.
#[derive(Clone, Copy)]
struct Begins {
    cost: u64,
    light: bool,
}

fn counters(globals: &mut GlobalSection) {
    // What runs before the first request, when it is instantiated, has as much as a request has.
    globals.global(GlobalType { val_type: ValType::I64, mutable: true, shared: false }, &ConstExpr::i64_const(i64::from(Limits::STEPS) * 1_000_000));
    globals.global(GlobalType { val_type: ValType::I32, mutable: true, shared: false }, &ConstExpr::i32_const(0));
}

type Res<T> = Result<T, Error<String>>;
fn no<T>(why: impl Into<String>) -> Res<T> {
    Err(Error::UserError(why.into()))
}

/// A stretch of so many instructions or more is counted where it begins, if it is run. Shorter ones are
/// not worth that: of those a part is counted where their function or their turn of a loop begins, this
/// one in so many. Of the arms of a `match` about so many are passed by. Code made to run every one of
/// them is this many times as fast as it is counted, and no more.
const LONG: u64 = 200;
const RUN: u64 = 8;
/// That is for the shortest, up to so many instructions together. Where there are more, as in the one
/// large loop that Go makes of each function, a turn passes nearly all of them by: the others are counted
/// where they begin.
const AHEAD: u64 = 1200;
/// Nothing costs more than this, which nobody has.
const MOST: u64 = 1 << 60;

/// Where something is taken off, and it is looked at whether anything is left: after so many
/// instructions of the function, and how much.
#[derive(Clone, Copy)]
struct Count {
    after: usize,
    cost: u64,
}

/// What of a function is counted where: `first`, what it takes to begin it, and `of`, what each
/// instruction does, and whether that is to be counted where it is done, however short the way.
fn counts(body: &FunctionBody, first: u64, of: &dyn Fn(&Op) -> (u64, bool)) -> Result<Vec<Count>, BinaryReaderError> {
    /// A stretch, and where the function or the turn it is in begins.
    struct Stretch {
        count: Count,
        home: usize,
        here: bool,
    }
    let begins = |after, cost, home| Stretch { count: Count { after, cost }, home, here: true };
    // `all` in the order they are written; `inside`: where the function or loop each block is in begins.
    let (mut all, mut inside, mut at) = (vec![begins(0, first, 0)], vec![0], 0);
    let mut r = body.get_operators_reader()?;
    while !r.eof() {
        let op = r.read()?;
        at += 1;
        let ((cost, here), last) = (of(&op), all.last_mut().expect("it has begun"));
        last.count.cost = (last.count.cost + cost).min(MOST);
        last.here |= here;
        let within = *inside.last().unwrap_or(&0);
        match op {
            Op::Loop { .. } => {
                inside.push(all.len());
                all.push(begins(at, BEGIN, all.len()));
                continue;
            }
            Op::Block { .. } | Op::Try { .. } | Op::TryTable { .. } => {
                inside.push(within);
                continue;
            }
            Op::If { .. } => inside.push(within),
            Op::End | Op::Delegate { .. } => {
                inside.pop();
            }
            Op::Else | Op::Catch { .. } | Op::CatchAll | Op::Br { .. } | Op::BrIf { .. } | Op::BrTable { .. } | Op::BrOnNull { .. } | Op::BrOnNonNull { .. } | Op::BrOnCast { .. } | Op::BrOnCastFail { .. } => {}
            _ => continue,
        }
        all.push(Stretch { count: Count { after: at, cost: 0 }, home: *inside.last().unwrap_or(&0), here: false });
    }
    let mut short = vec![vec![]; all.len()];
    for (n, stretch) in all.iter().enumerate() {
        if !stretch.here && stretch.count.cost < LONG {
            short[stretch.home].push(n);
        }
    }
    for (home, mut short) in short.into_iter().enumerate() {
        short.sort_by_key(|n| all[*n].count.cost);
        let mut ahead = 0;
        for n in short {
            let cost = all[n].count.cost;
            if ahead + cost > AHEAD {
                break;
            }
            ahead += cost;
            all[n].count.cost = 0;
        }
        all[home].count.cost += ahead.div_ceil(RUN);
    }
    Ok(all.into_iter().map(|stretch| stretch.count).filter(|count| count.cost > 0).collect())
}

/// Functions by whom each calls, in an order in which every one comes after those it calls; and one of
/// every circle there is among them.
fn callees_first(calls: &[Vec<usize>]) -> (Vec<usize>, Vec<bool>) {
    let (mut order, mut circles, mut met, mut done) = (vec![], vec![false; calls.len()], vec![false; calls.len()], vec![false; calls.len()]);
    for from in 0..calls.len() {
        if met[from] {
            continue;
        }
        met[from] = true;
        // The way down to here, and how many of its callees each has been through: a list, as a component
        // may have a way down that is as long as it likes.
        let mut way = vec![(from, 0)];
        while let Some((f, next)) = way.last_mut() {
            if let Some(&to) = calls[*f].get(*next) {
                *next += 1;
                if !met[to] {
                    met[to] = true;
                    way.push((to, 0));
                } else if !done[to] {
                    circles[to] = true;
                }
            } else {
                done[*f] = true;
                order.push(*f);
                way.pop();
            }
        }
    }
    (order, circles)
}

/// What an instruction takes by itself, however much it is about. Most take a step, and what only marks a
/// place none; the others leave the component's code for the engine's own, or are about to (ADR 89 has
/// what was measured).
fn alone(op: &Op) -> u64 {
    match op {
        Op::Block { .. } | Op::End | Op::Nop => 0,
        Op::Throw { .. } | Op::ThrowRef | Op::Rethrow { .. } | Op::MemoryGrow { .. } => 1000,
        Op::Try { .. } | Op::TryTable { .. } | Op::MemoryInit { .. } | Op::TableInit { .. } | Op::TableCopy { .. } | Op::TableFill { .. } | Op::TableGrow { .. } => 500,
        Op::ArrayNewData { .. } | Op::ArrayNewElem { .. } | Op::ArrayInitData { .. } | Op::ArrayInitElem { .. } | Op::TableSet { .. } | Op::MemoryAtomicNotify { .. } => 500,
        _ => 1,
    }
}

/// How many bytes a value takes where it is kept.
fn bytes(of: &StorageType) -> u64 {
    match of {
        StorageType::I8 => 1,
        StorageType::I16 => 2,
        StorageType::Val(Holds::I32 | Holds::F32) => 4,
        StorageType::Val(Holds::V128) => 16,
        StorageType::Val(_) => 8,
    }
}

impl Limited {
    /// How many bytes there are in one of this type, or in each element of an array of it.
    fn holds(&self, ty: u32) -> u64 {
        match self.types.get(ty as usize) {
            Some(Type::Holds(bytes)) => *bytes,
            _ => 0,
        }
    }
    /// How much is on top of the stack for an instruction that takes the longer the more there is, as the
    /// power of two it is to be multiplied by.
    fn sized(&self, op: &Op) -> Option<i64> {
        match op {
            Op::MemoryCopy { .. } | Op::MemoryFill { .. } | Op::MemoryInit { .. } => Some(-BYTES),
            Op::MemoryGrow { .. } => Some(PAGE),
            Op::TableCopy { .. } | Op::TableFill { .. } | Op::TableInit { .. } | Op::TableGrow { .. } => Some(ENTRY),
            Op::ArrayNew { array_type_index: ty } | Op::ArrayNewDefault { array_type_index: ty } | Op::ArrayNewData { array_type_index: ty, .. } | Op::ArrayNewElem { array_type_index: ty, .. } => Some(KEPT + i64::from(self.holds(*ty).max(1).ilog2())),
            Op::ArrayCopy { .. } | Op::ArrayFill { .. } | Op::ArrayInitData { .. } | Op::ArrayInitElem { .. } => Some(0),
            _ => None,
        }
    }
    fn of(wasm: &[u8], megabytes: u32) -> Result<Self, BinaryReaderError> {
        let mut it = Limited { types: vec![], globals: 0, memories: 0, tables: 0, pages: u64::from(megabytes) * 16, imported: 0, params: vec![], begins: vec![], counts: vec![], at: 0, placed: false };
        // `named`: what may be called by whoever does not say which it is.
        let (mut bodies, mut named) = (vec![], HashSet::new());
        let names = |named: &mut HashSet<u32>, value: wasmparser::ConstExpr| -> Result<(), BinaryReaderError> {
            for op in value.get_operators_reader() {
                if let Op::RefFunc { function_index } = op? {
                    named.insert(function_index);
                }
            }
            Ok(())
        };
        for payload in Parser::new(0).parse_all(wasm) {
            match payload? {
                Payload::TypeSection(section) => {
                    for group in section {
                        it.types.extend(group?.into_types().map(|t| match t.composite_type.inner {
                            CompositeInnerType::Func(f) => Type::Takes(f.params().len() as u32),
                            CompositeInnerType::Struct(s) => Type::Holds(s.fields.iter().map(|field| bytes(&field.element_type)).sum()),
                            CompositeInnerType::Array(a) => Type::Holds(bytes(&a.0.element_type)),
                            CompositeInnerType::Cont(_) => Type::Holds(0),
                        }));
                    }
                }
                Payload::ImportSection(section) => {
                    for import in section.into_imports() {
                        match import?.ty {
                            TypeRef::Func(_) | TypeRef::FuncExact(_) => it.imported += 1,
                            TypeRef::Global(_) => it.globals += 1,
                            TypeRef::Memory(_) => it.memories += 1,
                            TypeRef::Table(_) => it.tables += 1,
                            _ => {}
                        }
                    }
                }
                Payload::FunctionSection(section) => {
                    for ty in section {
                        it.params.push(match it.types.get(ty? as usize) {
                            Some(Type::Takes(params)) => *params,
                            _ => 0,
                        });
                    }
                }
                Payload::GlobalSection(section) => {
                    it.globals += section.count();
                    for global in section {
                        names(&mut named, global?.init_expr)?;
                    }
                }
                Payload::MemorySection(section) => it.memories += section.count(),
                Payload::TableSection(section) => {
                    it.tables += section.count();
                    for table in section {
                        if let wasmparser::TableInit::Expr(value) = table?.init {
                            names(&mut named, value)?;
                        }
                    }
                }
                Payload::ExportSection(section) => {
                    for export in section {
                        let export = export?;
                        if matches!(export.kind, ExternalKind::Func | ExternalKind::FuncExact) {
                            named.insert(export.index);
                        }
                    }
                }
                Payload::StartSection { func, .. } => {
                    named.insert(func);
                }
                Payload::ElementSection(section) => {
                    for element in section {
                        match element?.items {
                            ElementItems::Functions(functions) => {
                                for function in functions {
                                    named.insert(function?);
                                }
                            }
                            ElementItems::Expressions(_, values) => {
                                for value in values {
                                    names(&mut named, value?)?;
                                }
                            }
                        }
                    }
                }
                Payload::CodeSectionEntry(body) => bodies.push(body),
                _ => {}
            }
        }
        it.count(&bodies, named)?;
        Ok(it)
    }

    /// What is counted where, in every function: callees first, so that whoever calls one knows what it
    /// takes to begin.
    fn count(&mut self, bodies: &[FunctionBody], mut named: HashSet<u32>) -> Result<(), BinaryReaderError> {
        let mut calls = vec![vec![]; bodies.len()];
        for (body, calls) in bodies.iter().zip(&mut calls) {
            for op in body.get_operators_reader()? {
                match op? {
                    Op::Call { function_index } | Op::ReturnCall { function_index } => {
                        calls.extend(function_index.checked_sub(self.imported).map(|f| f as usize).filter(|f| *f < bodies.len()));
                    }
                    Op::RefFunc { function_index } => {
                        named.insert(function_index);
                    }
                    _ => {}
                }
            }
        }
        let (order, circles) = callees_first(&calls);
        self.begins = vec![None; bodies.len()];
        self.counts = vec![vec![]; bodies.len()];
        for f in order {
            if let Some(cost) = self.light(&bodies[f])? {
                self.begins[f] = Some(Begins { cost, light: true });
                continue;
            }
            let mut counts = counts(&bodies[f], BEGIN + self.locals(&bodies[f])?, &|op| self.cost(op))?;
            if !circles[f] && !named.contains(&(f as u32 + self.imported)) {
                self.begins[f] = Some(Begins { cost: counts.remove(0).cost, light: false });
            }
            self.counts[f] = counts;
        }
        Ok(())
    }

    /// All that a function takes, where that is little and always the same.
    fn light(&self, body: &FunctionBody) -> Result<Option<u64>, BinaryReaderError> {
        let mut all = self.locals(body)?;
        for op in body.get_operators_reader()? {
            let op = op?;
            let calls = matches!(op, Op::Loop { .. } | Op::Call { .. } | Op::CallIndirect { .. } | Op::CallRef { .. } | Op::ReturnCall { .. } | Op::ReturnCallIndirect { .. } | Op::ReturnCallRef { .. });
            all += self.cost(&op).0;
            if all > LIGHT || calls || self.sized(&op).is_some() {
                return Ok(None);
            }
        }
        Ok(Some(all))
    }

    /// What it takes to clear the locals of a function that has many.
    fn locals(&self, body: &FunctionBody) -> Result<u64, BinaryReaderError> {
        let mut has = 0;
        for local in body.get_locals_reader()? {
            has += u64::from(local?.0);
        }
        Ok(has.saturating_sub(LOCALS) * LOCAL)
    }
    /// What an instruction costs whoever does it: what it takes by itself, what it puts on the engine's heap,
    /// and what the function takes to begin that it calls. And whether it is to be counted where it is done:
    /// if one that calls others were counted for a part, and they for a part of that, there would in the
    /// end be nothing to count.
    fn cost(&self, op: &Op) -> (u64, bool) {
        let begins = match op {
            Op::Call { function_index } | Op::ReturnCall { function_index } => function_index.checked_sub(self.imported).and_then(|f| *self.begins.get(f as usize)?),
            _ => None,
        };
        let more = match op {
            Op::CallIndirect { .. } | Op::CallRef { .. } | Op::ReturnCallIndirect { .. } | Op::ReturnCallRef { .. } => LIGHT,
            Op::StructNew { struct_type_index: ty } | Op::StructNewDefault { struct_type_index: ty } => (HEAD + self.holds(*ty)) << KEPT,
            Op::ArrayNewFixed { array_type_index: ty, array_size } => (HEAD + self.holds(*ty) * u64::from(*array_size)) << KEPT,
            Op::ArrayNew { .. } | Op::ArrayNewDefault { .. } | Op::ArrayNewData { .. } | Op::ArrayNewElem { .. } => HEAD << KEPT,
            _ => begins.map_or(0, |begins| begins.cost),
        };
        (alone(op) + more, begins.is_some_and(|begins| !begins.light))
    }

    /// Traps if there is less than nothing left.
    fn stop(&self, f: &mut Function) {
        f.instruction(&I::GlobalGet(self.globals)).instruction(&I::I64Const(0)).instruction(&I::I64LtS);
        f.instruction(&I::If(BlockType::Empty)).instruction(&I::Unreachable).instruction(&I::End);
    }
    fn take(&self, f: &mut Function, count: Count) {
        f.instruction(&I::GlobalGet(self.globals)).instruction(&I::I64Const(count.cost as i64)).instruction(&I::I64Sub).instruction(&I::GlobalSet(self.globals));
        self.stop(f);
    }
    /// The same, for as much as is on top of the stack, which stays there.
    fn take_top(&self, f: &mut Function, kept: u32, times: i64) {
        f.instruction(&I::LocalTee(kept)).instruction(&I::GlobalGet(self.globals)).instruction(&I::LocalGet(kept)).instruction(&I::I64ExtendI32U);
        if times != 0 {
            f.instruction(&I::I64Const(times.abs())).instruction(if times < 0 { &I::I64ShrU } else { &I::I64Shl });
        }
        f.instruction(&I::I64Sub).instruction(&I::GlobalSet(self.globals));
        self.stop(f);
    }
}

impl Reencode for Limited {
    type Error = String;

    fn global_index(&mut self, global: u32) -> Res<u32> {
        if global >= self.globals { no(format!("it names a global it does not have ({global})")) } else { Ok(global) }
    }
    fn memory_type(&mut self, m: wasmparser::MemoryType) -> Res<MemoryType> {
        if m.memory64 || m.shared || m.page_size_log2.is_some() {
            return no("its memory is not of the usual kind: 32-bit, its own, in pages of 64 KB");
        }
        if m.initial > self.pages {
            return no(format!("it begins with {} MB of memory, and may have {}", m.initial.div_ceil(16), self.pages / 16));
        }
        Ok(MemoryType { maximum: Some(m.maximum.unwrap_or(self.pages).min(self.pages)), ..utils::memory_type(self, m) })
    }
    fn table_type(&mut self, t: wasmparser::TableType) -> Res<TableType> {
        if t.table64 || t.initial > TABLE {
            return no(format!("it has a table of {} entries, and may have {TABLE}", t.initial));
        }
        Ok(TableType { maximum: Some(t.maximum.unwrap_or(TABLE).min(TABLE)), ..utils::table_type(self, t)? })
    }
    fn parse_function_body(&mut self, code: &mut CodeSection, body: FunctionBody<'_>) -> Res<()> {
        let which = self.at;
        self.at += 1;
        let counts = self.counts.get_mut(which).map(std::mem::take).unwrap_or_default();
        // One more local, for how much an instruction is about to do.
        let (mut locals, mut had) = (vec![], self.params.get(which).copied().unwrap_or(0));
        for local in body.get_locals_reader()? {
            let (count, ty) = local?;
            had = had.saturating_add(count);
            locals.push((count, self.val_type(ty)?));
        }
        locals.push((1, ValType::I32));
        let mut f = Function::new(locals);
        let (mut counts, mut at) = (counts.into_iter().peekable(), 0);
        while let Some(count) = counts.next_if(|count| count.after == at) {
            self.take(&mut f, count);
        }
        let mut r = body.get_operators_reader()?;
        while !r.eof() {
            let op = r.read()?;
            if let Some(times) = self.sized(&op) {
                self.take_top(&mut f, had, times);
            }
            let grows = matches!(op, Op::MemoryGrow { .. });
            f.instruction(&self.instruction(op)?);
            at += 1;
            while let Some(count) = counts.next_if(|count| count.after == at) {
                self.take(&mut f, count);
            }
            if grows {
                f.instruction(&I::LocalTee(had)).instruction(&I::I32Const(-1)).instruction(&I::I32Eq).instruction(&I::If(BlockType::Empty));
                f.instruction(&I::I32Const(1)).instruction(&I::GlobalSet(self.globals + 1)).instruction(&I::End).instruction(&I::LocalGet(had));
            }
        }
        code.function(&f);
        Ok(())
    }
    fn parse_global_section(&mut self, globals: &mut GlobalSection, section: wasmparser::GlobalSectionReader<'_>) -> Res<()> {
        utils::parse_global_section(self, globals, section)?;
        counters(globals);
        self.placed = true;
        Ok(())
    }
    /// One that has no globals is given a section of them, before what comes after it.
    fn intersperse_section_hook(&mut self, module: &mut Module, _: Option<SectionId>, before: Option<SectionId>) -> Res<()> {
        let too_early = matches!(before, Some(SectionId::Custom | SectionId::Type | SectionId::Import | SectionId::Function | SectionId::Table | SectionId::Memory | SectionId::Tag | SectionId::Global));
        if !self.placed && !too_early {
            let mut globals = GlobalSection::new();
            counters(&mut globals);
            module.section(&globals);
            self.placed = true;
        }
        Ok(())
    }
    fn parse_export_section(&mut self, exports: &mut ExportSection, section: wasmparser::ExportSectionReader<'_>) -> Res<()> {
        utils::parse_export_section(self, exports, section)?;
        exports.export(LEFT, ExportKind::Global, self.globals).export(FULL, ExportKind::Global, self.globals + 1);
        Ok(())
    }
}

/// A component's code, made to count its steps and held to so much memory; or why it cannot be.
pub fn limited(wasm: &[u8], megabytes: u32) -> Result<Vec<u8>, String> {
    let mut it = Limited::of(wasm, megabytes).map_err(|e| e.to_string())?;
    for (has, may, what) in [(it.memories, 1, "memories"), (it.tables, TABLES, "tables")] {
        if has > may {
            return Err(format!("it has {has} {what}, and may have {may}"));
        }
    }
    let mut module = Module::new();
    it.parse_core_module(&mut module, Parser::new(0), wasm).map_err(|e| match e {
        Error::UserError(why) => why,
        other => other.to_string(),
    })?;
    Ok(module.finish())
}

#[cfg(test)]
mod tests {
    use super::*;
    use wasmtime::{Config, Engine, Instance, Store, Val};

    /// Runs `go` with so many steps: what it gave, what is left, and whether it was refused memory.
    fn run(wasm: &[u8], steps: i64, given: i32) -> (Option<i32>, i64, bool) {
        let mut config = Config::new();
        config.wasm_tail_call(true).wasm_gc(true).wasm_function_references(true).wasm_exceptions(true);
        let engine = Engine::new(&config).unwrap();
        let mut store = Store::new(&engine, ());
        let instance = Instance::new(&mut store, &wasmtime::Module::new(&engine, wasm).unwrap(), &[]).unwrap();
        let (left, full) = (instance.get_global(&mut store, LEFT).unwrap(), instance.get_global(&mut store, FULL).unwrap());
        left.set(&mut store, Val::I64(steps)).unwrap();
        let said = instance.get_typed_func::<i32, i32>(&mut store, "go").unwrap().call(&mut store, given).ok();
        (said, left.get(&mut store).unwrap_i64(), full.get(&mut store).unwrap_i32() != 0)
    }
    fn made(body: &str) -> Vec<u8> {
        limited(&wat::parse_str(format!("(module (memory (export \"memory\") 1) (global $stack (mut i32) (i32.const 1024)) {body})")).unwrap(), 2).unwrap()
    }

    #[test]
    fn what_never_ends_is_ended() {
        for endless in [
            "(func (export \"go\") (param i32) (result i32) (loop $l (br $l)) (i32.const 1))",
            "(func $f (param i32) (result i32) (call $f (local.get 0))) (func (export \"go\") (param i32) (result i32) (return_call $f (local.get 0)))",
            "(func $f (export \"go\") (param i32) (result i32) (return_call $f (local.get 0)))",
            "(table 1 funcref) (elem (i32.const 0) $f) (type $t (func (param i32) (result i32))) (func $f (export \"go\") (type $t) (return_call_indirect (type $t) (local.get 0) (i32.const 0)))",
        ] {
            let (said, left, _) = run(&made(endless), 100_000, 0);
            // A function that calls itself without end may run out of stack before it runs out of steps.
            assert!(said.is_none() && (left < 0 || endless.contains("(call $f")), "{endless}: {left}");
        }
    }

    #[test]
    fn it_does_what_it_did_and_is_counted() {
        let sum = made("(func (export \"go\") (param $n i32) (result i32) (local $s i32) (loop $l (local.set $s (i32.add (local.get $s) (local.get $n))) (br_if $l (local.tee $n (i32.sub (local.get $n) (i32.const 1))))) (local.get $s))");
        let (ten, after_ten, _) = run(&sum, 1_000_000, 10);
        let (more, after_more, _) = run(&sum, 1_000_000, 1010);
        assert_eq!((ten, more), (Some(55), Some(510_555)));
        // A turn is nine instructions, and the counting is not counted.
        assert_eq!((after_ten - after_more) / 1000, BEGIN as i64 + 9);
        assert_eq!(run(&sum, 5_000, 1010).0, None);
    }

    #[test]
    fn one_without_globals_is_counted_too() {
        let bare = limited(&wat::parse_str("(module (func (export \"go\") (param i32) (result i32) (loop (br 0)) (i32.const 1)))").unwrap(), 2).unwrap();
        assert!(run(&bare, 10_000, 0).1 < 0);
    }

    #[test]
    fn a_long_way_not_taken_is_not_counted() {
        let long = "(drop (i32.const 1))".repeat(500);
        let go = |inside: &str| format!("(func (export \"go\") (param $n i32) (result i32) (loop $l (if (i32.eq (local.get $n) (i32.const 1)) (then {inside})) (br_if $l (local.tee $n (i32.sub (local.get $n) (i32.const 1))))) (i32.const 1))");
        let used = |body: &str, n| 1_000_000 - run(&made(body), 1_000_000, n).1;
        // A thousand turns, and once a thousand instructions: not a million.
        assert!((1000 * BEGIN as i64..1000 * (BEGIN as i64 + 12)).contains(&used(&go(&long), 1000)), "{}", used(&go(&long), 1000));
        // And where it is run each time, it is counted each time.
        let always = go(&long).replace("i32.eq (local.get $n) (i32.const 1)", "i32.ne (local.get $n) (i32.const 0)");
        assert_eq!(run(&made(&always), 900_000, 1000).0, None);
    }

    #[test]
    fn many_short_ways_are_counted_for_a_part() {
        // Four hundred of them, five instructions each before it and three in it, and all are run.
        let short = "(if (i32.ne (local.get $n) (i32.const 0)) (then (drop (i32.const 1))))".repeat(400);
        let all = format!("(func (export \"go\") (param $n i32) (result i32) (loop $l {short} (br_if $l (local.tee $n (i32.sub (local.get $n) (i32.const 1))))) (i32.const 1))");
        let a_turn = (10_000_000 - run(&made(&all), 10_000_000, 1000).1) / 1000;
        assert!((BEGIN as i64 + 400 * 7 / RUN as i64..=BEGIN as i64 + 400 * 8).contains(&a_turn), "{a_turn}");
    }

    #[test]
    fn what_a_function_takes_to_begin_is_counted_by_whoever_calls_it() {
        let used = |functions: &str, turn: &str| {
            let go = format!("(func (export \"go\") (param $n i32) (result i32) (loop {turn} (br_if 0 (local.tee $n (i32.sub (local.get $n) (i32.const 1))))) (i32.const 1))");
            let wasm = made(&format!("(type $f (func)) (table 1 funcref) {functions} {go}"));
            let after = |turns| run(&wasm, 10_000_000, turns).1;
            (after(10) - after(1010)) / 1000
        };
        let (begin, turn) = (BEGIN as i64, used("", ""));
        // One of a few steps is no more than those. A larger one has begun, too.
        let hundred = "(drop (i32.const 1))".repeat(50);
        let (few, many) = ("(func $f (type $f) (drop (i32.const 1)))", format!("(func $f (type $f) {hundred})"));
        assert_eq!(used(few, "(call $f)"), turn + 1 + 2);
        assert_eq!(used(&many, "(call $f)"), turn + 1 + 100 + begin);
        // Those that it calls in turn are counted with it, by whoever calls the first.
        let two = format!("(func $g (type $f) {hundred}) (func $f (type $f) (call $g) (call $g))");
        assert_eq!(used(&two, "(call $f)"), turn + 1 + begin + 2 * (1 + 100 + begin));
        // By reference nobody knows which it is: a large one counts for itself.
        let named = "(elem (i32.const 0) $f)";
        let by_reference = "(call_indirect (type $f) (i32.const 0))";
        assert_eq!(used(&format!("{few} {named}"), by_reference), turn + 2 + LIGHT as i64);
        assert_eq!(used(&format!("{many} {named}"), by_reference), turn + 2 + LIGHT as i64 + 100 + begin);
        assert_eq!(used(&format!("{many} {named}"), "(call $f)"), turn + 1 + 100 + begin);
    }

    #[test]
    fn however_functions_call_each_other_it_is_counted() {
        let go = "(func (export \"go\") (param i32) (result i32) (call $f0 (i32.const 60)) (i32.const 1))";
        let chain = |body: &dyn Fn(usize) -> String| (0..60).map(|n| format!("(func $f{n} (type $t) {})", body(n + 1))).collect::<String>() + "(func $f60 (type $t))";
        // Each does what the next one does twice, sixty times over: that would take years.
        let twice = |to: &str| format!("{to} {to}");
        for (what, functions) in [
            ("always", chain(&|next| twice(&format!("(call $f{next} (local.get 0))")))),
            ("in one arm", chain(&|next| format!("(if (local.get 0) (then {}))", twice(&format!("(call $f{next} (local.get 0))"))))),
            ("itself", format!("(func $f0 (type $t) (if (local.get 0) (then {})))", twice("(call $f0 (i32.sub (local.get 0) (i32.const 1)))"))),
            ("in a circle", format!("(func $f0 (type $t) (if (local.get 0) (then {}))) (func $f1 (type $t) (call $f0 (i32.sub (local.get 0) (i32.const 1))))", twice("(call $f1 (local.get 0))"))),
            ("by reference", format!("(table 1 funcref) (elem (i32.const 0) $f0) (func $f0 (type $t) (if (local.get 0) (then {})))", twice("(call_indirect (type $t) (i32.sub (local.get 0) (i32.const 1)) (i32.const 0))"))),
        ] {
            let (said, left, _) = run(&made(&format!("(type $t (func (param i32))) {functions} {go}")), 1_000_000, 0);
            assert!(said.is_none() && left < 0, "{what}: {left}");
        }
    }

    #[test]
    fn a_turn_that_passes_most_ways_by_is_not_counted_for_them() {
        // As Go makes its functions: one loop, and in each turn one of three hundred ways, of thirty steps.
        let way = "(drop (i32.const 1))".repeat(15);
        let ways: String = (0..300).map(|_| format!("{way} (br $next) end ")).collect();
        let to: String = (0..300).map(|n| format!("{n} ")).collect();
        let body = format!("(func (export \"go\") (param $n i32) (result i32) loop $l block $next {} local.get $n br_table {to} {ways} end (br_if $l (local.tee $n (i32.sub (local.get $n) (i32.const 1)))) end (i32.const 1))", "block ".repeat(300));
        let wasm = made(&body);
        let a_turn = (run(&wasm, 10_000_000, 10).1 - run(&wasm, 10_000_000, 1010).1) / 1000;
        assert!((BEGIN as i64 + 30..BEGIN as i64 + 30 + (AHEAD / RUN) as i64 + 20).contains(&a_turn), "{a_turn}");
    }

    #[test]
    fn what_is_long_in_one_instruction_is_counted_by_its_length() {
        let fill = made("(func (export \"go\") (param i32) (result i32) (memory.fill (i32.const 0) (i32.const 7) (local.get 0)) (i32.load8_u (i32.const 9)))");
        let (said, left, _) = run(&fill, 100_000, 65_536);
        assert_eq!(said, Some(7));
        assert!((83_000..84_000).contains(&left), "{left}");
        assert_eq!(run(&fill, 16_000, 65_536).0, None);
        let arrays = made("(type $a (array i8)) (func (export \"go\") (param i32) (result i32) (array.len (array.new_default $a (local.get 0))))");
        assert_eq!(run(&arrays, 100_000, 500).0, Some(500));
        assert_eq!(run(&arrays, 100_000, 200_000).0, None);
    }

    #[test]
    fn what_takes_more_than_a_step_is_counted_for_more() {
        let used = |inside: &str| {
            let types = "(type $a (array i8)) (type $w (array i64)) (type $s (struct (field i64) (field i32) (field (mut i8)))) (tag $t) (table $e 2 funcref) (global $any (mut anyref) (ref.null any))";
            let (said, left, _) = run(&made(&format!("{types} (func (export \"go\") (param i32) (result i32) {inside} (i32.const 1))")), 1_000_000, 0);
            assert_eq!(said, Some(1), "{inside}");
            1_000_000 - left
        };
        // Beside a few steps for the function itself.
        let is = |inside: &str, much: i64| {
            let used = used(inside) - BEGIN as i64;
            assert!((much..much + 10).contains(&used), "{inside}: {used}, not {much}");
        };
        // What is thrown, also where it is caught at once, and a table that is written to.
        is("(block $h (try_table (catch_all $h) (throw $t)))", 1500);
        is("(table.set $e (i32.const 0) (ref.null func))", 500);
        // What the engine keeps for it, by how many bytes that is.
        is("(global.set $any (struct.new_default $s))", (16 + 8 + 4 + 1) * 8);
        is("(global.set $any (array.new_default $a (i32.const 1000)))", (16 + 1000) * 8);
        is("(global.set $any (array.new_default $w (i32.const 1000)))", (16 + 8 * 1000) * 8);
        // A few locals are free, and thousands are not.
        assert_eq!(used(&format!("(local {})", "i64 ".repeat(100))), 0);
        is(&format!("(local {})", "i64 ".repeat(5100)), 20_000);
    }

    #[test]
    fn it_has_no_more_memory_than_it_may() {
        let grow = made("(func (export \"go\") (param i32) (result i32) (memory.grow (local.get 0)))");
        // It has two megabytes, which are 32 pages, and began with one.
        assert_eq!(run(&grow, 1_000_000, 31), (Some(1), 1_000_000 - (31 << PAGE) - BEGIN as i64 - 1001, false));
        let (said, _, full) = run(&grow, 1_000_000, 32);
        assert_eq!((said, full), (Some(-1), true));
        let large = wat::parse_str("(module (memory 40))").unwrap();
        assert_eq!(limited(&large, 2).unwrap_err(), "it begins with 3 MB of memory, and may have 2");
        assert!(limited(&large, 3).is_ok());
        // Nor by having several.
        let several = |what: &str, n| limited(&wat::parse_str(format!("(module {})", what.repeat(n))).unwrap(), 2);
        assert_eq!(several("(memory 1)", 20).unwrap_err(), "it has 20 memories, and may have 1");
        assert_eq!(several("(table 1 funcref)", 5).unwrap_err(), "it has 5 tables, and may have 4");
        assert!(several("(table 1 funcref)", 4).is_ok());
    }

    #[test]
    fn it_cannot_reach_the_counter() {
        // As it was written this names a global it does not have, which would be the counter.
        for body in ["i64.const 1000000 global.set 1", "global.get 1 drop", "i32.const 0 global.set 2"] {
            let mut wasm = wat::parse_str("(module (global (mut i32) (i32.const 0)) (func (export \"go\") nop nop nop nop nop nop nop nop nop nop))").unwrap();
            let code = wat::parse_str(format!("(module (global (mut i32) (i32.const 0)) (global (mut i64) (i64.const 0)) (global (mut i32) (i32.const 0)) (func (export \"go\") {body}))")).unwrap();
            let section = |of: &[u8]| Parser::new(0).parse_all(of).find_map(|p| match p { Ok(Payload::CodeSectionStart { unchecked_range, .. }) => Some(unchecked_range), _ => None }).unwrap();
            let (to, from) = (section(&wasm), section(&code));
            let size = (from.end - from.start) as u8;
            wasm.splice(to.start as usize - 1..to.end as usize, std::iter::once(size).chain(code[from.start as usize..from.end as usize].iter().copied()));
            assert!(limited(&wasm, 2).unwrap_err().starts_with("it names a global it does not have"), "{body}");
        }
    }

    #[test]
    fn a_name_of_its_own_for_the_counter_does_not_load() {
        let own = limited(&wat::parse_str("(module (global (export \"$appd_left\") (mut i64) (i64.const 0)))").unwrap(), 2).unwrap();
        assert!(wasmtime::Module::new(&Engine::default(), own).is_err());
    }
}
