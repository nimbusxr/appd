// Blocks, drawn with React Native's own views: what a component says is on a screen, out of small parts.
//
//   <Blocks blocks={blocks} panel={panel} around={{ go, media, theme, pieces: { scanner: Scanner } }} />
//
// A block that is the same object as before is not drawn again, and one with a `key` is the one it was, wherever it stands now. A block that
// nothing here knows, and a piece that the application has nothing for (`pieces`), is replaced by its `fallback`, or left out.
import type { Style } from "@nimbusxr/appd-web/blocks/look";
import { acts, doing, INPUTS, list, number, states, which, whys, within } from "@nimbusxr/appd-web/blocks/says";
import { Component, createContext, memo, useContext, useEffect, useLayoutEffect, useMemo, useRef, useState, useSyncExternalStore, type ComponentRef, type ReactNode } from "react";
import { Animated, Image, Modal, PixelRatio, Pressable, ScrollView, StyleSheet, Text, useColorScheme, useWindowDimensions, View, type AccessibilityRole, type PressableProps, type ViewStyle } from "react-native";
import { GestureHandlerRootView } from "react-native-gesture-handler";
import Svg, { Path } from "react-native-svg";
import { beside, columns } from "./columns.ts";
import { Dragged } from "./dragged.tsx";
import { Field } from "./inputs.tsx";
import { long } from "./long.ts";
import { box, FIRST, lettered, paints, Palette, text, type Letters } from "./look.ts";
import { Moved } from "./moved.tsx";
import { FEW, Many, Scrolled, Sticky, useScrolled } from "./scrolled.tsx";
import { useSize, type Size } from "./size.ts";
import { ASKED, CANNOT, Stage, type Actor, type Around, type Block, type On } from "./stage.ts";

/** What can be drawn here so far. */
const KINDS: ReadonlySet<string> = new Set(["row", "column", "layers", "over", "grid", "table", "scroll", "text", "image", "path", "piece", ...INPUTS]);

/** What a block has from those around it. */
export interface Here {
  stage: Stage; palette: Palette; letters: Letters; actor?: Actor;
  /** What it is scrolled in. */
  scroll?: Scrolled;
  /** The screen itself, where that scrolls. */
  page?: Scrolled;
  /** It is one of many: a view stands around each. */
  rowed?: boolean;
  /** How wide a column of the grid is that it stands in. */
  column?: number;
  /** How much is in sight of the row that it is scrolled in: of that its width may be a share. Nothing yet, where nobody knows. */
  sight?: number;
  /** The columns of the table that it is a row of. */
  columns?: Columns;
  /** Tells the layers that it stands in how high it is, where these are as wide as what is in them. */
  tall?: (key: string, height: number) => void;
}
export const Here = createContext<Here>(null!);

/** The blocks of one panel, one below the other. */
export function Blocks({ blocks, panel, around }: { blocks: readonly Block[]; panel: On; around: Around }): ReactNode {
  const dark = useColorScheme() === "dark", [stage] = useState(() => new Stage()), palette = useMemo(() => new Palette(around.theme ?? {}, dark), [around.theme, dark]);
  stage.panel = panel; stage.around = around;
  useMemo(() => stage.learns(blocks), [stage, blocks]);
  useEffect(() => stage.begin(), [stage]);
  const here = useMemo<Here>(() => ({ stage, palette, letters: FIRST, page: around.page }), [stage, palette, around.page]), ref = useRef<ComponentRef<typeof View>>(null), laid = useSize(ref, (width) => stage.width(width));
  return <Here.Provider value={here}><View ref={ref} onLayout={laid}><Lots blocks={blocks} /></View></Here.Provider>;
}

/** One below the other, or one beside the other, of which there may be very many. `more`: what is there goes on, and what for is said when somebody comes near its end. */
function Lots({ blocks, across = false, gap = 0, align, more }: { blocks: readonly Block[]; across?: boolean; gap?: number; align?: ViewStyle["alignItems"]; more?: unknown }): ReactNode {
  const around = useContext(Here), { panel } = around.stage, by = useScrolled(across), up = across ? "row" : "column", goesOn = useRef(false), many = useRef(false);
  const there = useMemo(() => blocks.filter((block) => block && typeof block === "object"), [blocks]), names = useMemo(() => which(there), [there]);
  const stays = useMemo(() => there.flatMap((block, at) => (block.sticky ? [at] : [])), [there]);
  // (Once it was many it stays that: or whatever is in it would begin anew.)
  goesOn.current ||= !!more; many.current ||= goesOn.current || there.length > FEW;
  if (!by || !many.current) return all(blocks, up);
  const sees = goesOn.current ? (from: number, to: number, end: boolean): void => { panel.sees(there.slice(from, to).flatMap((block) => (block.key ? [String(block.key)] : []))); if (more && end) void panel.more(); } : undefined;
  return <Many names={names} gap={gap} across={across} align={align} stays={stays} sees={sees} draw={(at) => <Left block={there[at]!}><One block={there[at]!} up={up} at={names[at]!} /></Left>} />;
}

/** What the application has for a `piece`. When it is not there any more, nothing of it happens: a code that was still being read lends no book. */
function Pieced({ it, body }: { it: Block; body: any }): ReactNode {
  const { stage, palette } = useContext(Here), Piece = stage.around.pieces![body.name]!, there = useRef(true);
  useEffect(() => { there.current = true; return () => { there.current = false; }; }, []);
  const happened = (what: string, values: Record<string, unknown> = NOTHING): void => {
    // (What another device handed over is read by this one, whatever the component would have done with it.)
    if (!there.current || Object.values(values).some((one) => stage.panel.takes(one))) return;
    for (const one in values) stage.panel.put(one, values[one]);
    const then = doing(it.on?.[what]); if (then) void stage.does(then);
  };
  return <Piece says={stage.told(body.says)} happened={happened} value={(one) => stage.panel.given(one)} put={(one, value) => stage.panel.put(one, value)} color={(said) => palette.color(said)} cannot={() => stage.isnt(body.name)} draw={(blocks, free) => <Inside blocks={blocks} free={free} />} />;
}
/** Blocks that a piece draws inside itself. */
function Inside({ blocks, free = false }: { blocks: readonly Block[]; free?: boolean }): ReactNode {
  const { stage } = useContext(Here); useMemo(() => stage.learns(blocks, true), [stage, blocks]);
  return <View pointerEvents="box-none" style={free ? FREE : INSIDE}>{all(blocks, free ? "row" : "layers")}</View>;
}
const INSIDE: ViewStyle = { flexDirection: "row", flexGrow: 1 }, FREE: ViewStyle = { flexDirection: "row", maxWidth: "100%" };

/** Each of them, as the one it was before. */
function all(blocks: readonly Block[], up: string, around = (one: ReactNode, _i: number, _block: Block): ReactNode => one): ReactNode {
  const there = blocks.filter((block) => block && typeof block === "object"), names = which(there);
  return there.map((block, i) => around(<Left key={names[i]} block={block}><One block={block} up={up} at={names[i]!} /></Left>, i, block));
}
/** One that cannot be drawn is left out, and takes no other with it. */
class Left extends Component<{ block: Block; children: ReactNode }, { out?: Block }> {
  override state: { out?: Block } = {};
  static getDerivedStateFromError(): { out?: Block } { return { out: {} }; }
  override componentDidCatch(error: unknown): void { console.warn("a block that cannot be drawn is left out", error); }
  override componentDidUpdate(before: { block: Block }): void { if (this.state.out && before.block !== this.props.block) this.setState({ out: undefined }); }
  override render(): ReactNode { return this.state.out ? null : this.props.children; }
}

interface Its { block: Block; up: string; at: string }
const One = memo(function One(its: Its): ReactNode {
  const { stage } = useContext(Here);
  for (let it: any = its.block; it && typeof it === "object"; it = it.fallback) if (it.piece) return <OrElse {...its} />;
  return known(stage, its);
}, (was, now) => was.block === now.block && was.up === now.up);
/** One with a piece in it. That may find that it cannot be here, and then what is said to be there instead is drawn. */
function OrElse(its: Its): ReactNode {
  const { stage } = useContext(Here); useSyncExternalStore(useMemo(() => stage.hears([CANNOT]), [stage]), () => stage.cannot.size);
  return known(stage, its);
}
function known(stage: Stage, { block, up, at }: Its): ReactNode {
  const it = stage.known(block, KINDS);
  return it && <Drawn key={it[0]} block={block} up={up} at={at} kind={it[0]} it={it[1]} />;
}

const NOTHING: Block = {};
const ROLES: Record<string, AccessibilityRole> = { heading: "header", button: "button", image: "image", none: "none" };
/** What the narrower of these words of a style says: where a block is so large, or somewhere else, its letters stand in a box of their own. */
const BARE = /^(margin\w+|(min|max)?[wW]idth|flex\w+|alignSelf|opacity)$/;

function Drawn({ block, up, at, kind, it }: Its & { kind: string; it: Block }): ReactNode {
  const around = useContext(Here), { stage, palette } = around, body = it[kind], input = INPUTS.has(kind);
  const press = input || kind === "piece" ? undefined : doing(it.press), hold = doing(it.hold);
  const [down, setDown] = useState(false);
  // (It says a press, and there is none: the shell has no such screen.)
  const actor = useMemo<Actor | undefined>(() => (it.press && !input ? { press, down } : around.actor), [it, press, down, input, around.actor]);
  const names = useMemo(() => stage.heeds(block, it, kind, press), [stage, block, it, kind, press]);
  const so = useSyncExternalStore(useMemo(() => stage.hears(names), [stage, String(names)]), () => stage.so(block, it, kind, actor));
  const holds: number[] = so ? JSON.parse(so)[0] : [];
  const style: Style = useMemo(() => Object.assign({}, it.style, ...states(it).filter((_, i) => holds[i]).map((one) => one.style)), [it, String(holds)]);
  const letters = useMemo(() => lettered(around.letters, style, palette), [around.letters, style, palette]);
  const here = useMemo<Here>(() => (letters === around.letters && actor === around.actor && !around.column && around.sight === undefined && !around.columns && !around.tall && !around.rowed ? around : { ...around, letters, actor, column: undefined, sight: undefined, columns: undefined, tall: undefined, rowed: undefined }), [around, letters, actor]);
  // Which refusals are said here: the others are for the application to say.
  useEffect(() => {
    const said = kind === "text" ? [body, ...list(body.spans)].flatMap((one) => whys(one) ?? []).map((name) => stage.named(name)) : [];
    for (const name of said) stage.tells.set(name, (stage.tells.get(name) ?? 0) + 1);
    return () => { for (const name of said) stage.tells.set(name, stage.tells.get(name)! - 1); };
  }, [stage, it]);
  if (!so) return null;

  const layered = up === "layers" || up === "hug" || up === "over", base = box(style, up, palette) as Record<string, any>;
  // What says nothing of its place in layers is as large as they are, a shape and a picture too.
  const fills = layered && (kind === "path" || kind === "image") && !["left", "top", "right", "bottom", "alignSelf", "justifySelf", "width", "height"].some((word) => style[word] !== undefined && style[word] !== null);
  if (fills) Object.assign(base, StyleSheet.absoluteFill);
  const cell = layered && (base.position !== "absolute" || fills);
  if (cell && !fills) { delete base.alignSelf; base.flexShrink = 1; if (!style.alignSelf || style.alignSelf === "stretch") base.flexGrow = 1; }
  // In a grid it is as wide as its column. One that says something else of its width stands in a view that is.
  const own = up === "grid" && !!around.column && [style.width, style.maxWidth, style.justifySelf].some((said) => said !== undefined && said !== null);
  const column: ViewStyle | undefined = own ? { width: around.column, alignSelf: base.alignSelf, alignItems: base_(style.justifySelf) as ViewStyle["alignItems"] } : undefined;
  if (own) { delete base.alignSelf; base.flexGrow = 1; } else if (up === "grid" && around.column) base.width = around.column;
  if (up === "row" && around.sight !== undefined && typeof base.width === "string") base.width = around.sight ? (around.sight * parseInt(base.width)) / 100 : undefined;
  // (What is placed by edges has its share of all of what it stands in, and Yoga takes the padding off: so it is placed in a view that is as large as all of it.)
  const placed = base.position === "absolute" && typeof base.width === "string" && (base.left ?? base.right) !== undefined && (base.top ?? base.bottom) !== undefined;
  // What stays at the upper edge lies over what goes by under it.
  const head = up === "table" && around.columns?.head === block, stays = head || (up === "column" && !!it.sticky);
  if (stays) { delete base.top; if (head) base.backgroundColor ??= palette.color("paper"); }

  const label = it.label ?? press?.name ?? (kind === "path" || kind === "image" ? press?.label : undefined);
  const role = it.role ? ROLES[it.role] : press ? (typeof press.to === "string" ? "link" : "button") : undefined;
  const does: PressableProps | undefined = press || hold ? {
    onPress: press && (() => void stage.does(press)), onPressIn: () => setDown(true), onPressOut: () => setDown(false), onLongPress: hold && (() => void stage.does(hold)), delayLongPress: 500, disabled: !!press?.disabled,
    // (What can be pressed inside is found by whoever goes by ear only where the whole is not one thing to them.)
    accessible: !!label || !acts(it),
  } : undefined;
  const says = { accessibilityLabel: typeof label === "string" ? label : undefined, accessibilityRole: role, "aria-hidden": it.role === "none" || (kind === "path" && !label && !press) || undefined,
    accessibilityState: press ? { disabled: !!press.disabled, busy: !!press.sending && !press.each } : undefined };
  const boxed: Boxed = { it, said: style, base, does, says, moves: !!(it.follow || it.drag || it.transition || style.scale !== undefined || style.rotate !== undefined || style.translateX !== undefined || style.translateY !== undefined) };

  let drawn: ReactNode;
  if (kind === "text") {
    const { spans, lines, value } = body, letter = text(letters, palette);
    const words = Array.isArray(spans) ? spans.map((one, i) => <Text key={i} style={text(lettered(letters, one?.style ?? {}, palette), palette)}>{stage.text(one ?? {})}</Text>) : typeof value === "string" ? value : stage.text(body);
    const more = { numberOfLines: number(lines) ? lines : undefined };
    drawn = !does && !boxed.moves && !paints(style) && Object.keys(base).every((word) => BARE.test(word))
      ? <Text {...says} {...more} style={[letter, base]}>{words}</Text>
      : <Box {...boxed}><Text {...more} style={letter}>{words}</Text></Box>;
  } else if (up === "table" && around.columns) drawn = <Box {...boxed} base={{ alignItems: "center", ...base }} lays="row">{all(within(it), "row", (one, i, block) => <Cell key={i} at={i} row={at} columns={around.columns!} base={base} stands={base_(block.style?.alignSelf)}>{one}</Cell>)}</Box>;
  else if (kind === "table") drawn = <Table boxed={boxed} body={body} />;
  else if (kind === "row") drawn = <Box {...boxed} lays="row">{all(within(it), "row")}</Box>;
  else if (kind === "column") drawn = <Box {...boxed} lays="column"><Lots blocks={within(it)} gap={base.gap} align={base.alignItems} /></Box>;
  else if (kind === "layers") {
    // (As wide as what is in them, where nothing says how wide they are and they are not made as wide as what they stand in.)
    const hugs = base.width === undefined && !base.flexGrow && (up === "row" || (up === "column" && !!style.alignSelf && style.alignSelf !== "stretch") || (layered && !!style.justifySelf && style.justifySelf !== "stretch"));
    drawn = hugs ? <Hug boxed={boxed}>{all(within(it), "hug")}</Hug> : <Box {...boxed} lays="row">{all(within(it), "layers")}</Box>;
  } else if (kind === "grid") drawn = <Grid boxed={boxed} body={body} kids={within(it)} />;
  else if (kind === "scroll") drawn = <Scroll boxed={boxed} body={body} up={up} />;
  else if (kind === "over") return <Here.Provider value={{ ...here, page: undefined, scroll: undefined }}><Over boxed={boxed} close={doing(body.close)}>{all(within(it), "over")}</Over></Here.Provider>;
  else if (kind === "image") drawn = <Picture boxed={boxed} body={body} />;
  else if (kind === "path") drawn = <Shape boxed={boxed} body={body} style={style} fills={fills} />;
  else if (kind === "piece") drawn = <Box {...boxed}><Pieced it={it} body={body} /></Box>;
  else drawn = <Field it={it} kind={kind} base={base} letters={letters} />;

  if (here !== around) drawn = <Here.Provider value={here}>{drawn}</Here.Provider>;
  if (stays) return <Sticky top={!head && number(style.top) ? style.top : 0} deep={around.rowed ? 1 : 0}>{drawn}</Sticky>;
  if (column) return <View pointerEvents="box-none" style={column}>{drawn}</View>;
  if (placed) return <View pointerEvents="box-none" style={[StyleSheet.absoluteFill, { zIndex: base.zIndex }]}>{drawn}</View>;
  if (!cell) return drawn;
  // The layers of one place: each is as wide as all of it and takes none of its width from the next, so that they lie on each other and it is
  // as high as the highest of them. (React Native has no grid.)
  const lays = { justifyContent: base_(style.alignSelf), alignItems: base_(style.justifySelf) ?? "stretch" } as ViewStyle;
  return up === "hug" ? <Hugged at={at} lays={lays}>{drawn}</Hugged> : <View pointerEvents="box-none" style={[LAYER, lays]}>{drawn}</View>;
}
const LAYER: ViewStyle = { width: "100%", marginRight: "-100%" };
const base_ = (v: unknown): string | undefined => (v === "start" ? "flex-start" : v === "end" ? "flex-end" : typeof v === "string" ? v : undefined);

/** What a block's own view is made with. */
interface Boxed { it: Block; said: Style; base: Record<string, any>; does?: PressableProps; says: object; moves: boolean }
function Box({ it, said, base, does, says, moves, lays, size, children }: Boxed & { lays?: "row" | "column"; size?: Size; children?: ReactNode }): ReactNode {
  const ref = useRef<ComponentRef<typeof View>>(null), laid = useSize(ref, moves ? undefined : size), style = lays === "row" ? [{ flexDirection: "row" } as const, base] : base;
  const its = { it, said, style, does, says, size, children };
  if (moves && it.drag) return <Dragged {...its} padding={{ across: [base.paddingLeft ?? 0, base.paddingRight ?? 0], down: [base.paddingTop ?? 0, base.paddingBottom ?? 0] }} />;
  if (moves) return <Moved {...its} />;
  if (does) return <Pressable {...does} {...says} ref={ref} onLayout={laid} style={style}>{children}</Pressable>;
  // (Where it draws nothing, a finger is on what lies under it.)
  return <View {...says} ref={ref} pointerEvents={paints(said) ? "auto" : "box-none"} onLayout={laid} style={style}>{children}</View>;
}

/** Layers that are as wide as the widest of what is in them: that is one below the other, and so each says how high it is. */
function Hug({ boxed, children }: { boxed: Boxed; children: ReactNode }): ReactNode {
  const around = useContext(Here), [height, setHeight] = useState(0), [high] = useState(() => new Map<string, number>());
  const here = useMemo<Here>(() => ({ ...around, tall: (key, h) => { if (h) high.set(key, h); else high.delete(key); setHeight(Math.max(0, ...high.values())); } }), [around, high]);
  return <Here.Provider value={here}><Box {...boxed} base={{ ...boxed.base, minHeight: Math.max(height, boxed.base.minHeight ?? 0) }}>{children}</Box></Here.Provider>;
}
function Hugged({ at, lays, children }: { at: string; lays: ViewStyle; children: ReactNode }): ReactNode {
  const { tall } = useContext(Here), [height, setHeight] = useState(0), ref = useRef<ComponentRef<typeof View>>(null);
  const laid = useSize(ref, (_width, h) => { if (h !== height) { setHeight(h); tall?.(at, h); } });
  useLayoutEffect(() => () => tall?.(at, 0), []);
  return <View ref={ref} pointerEvents="box-none" onLayout={laid} style={{ marginBottom: -height, alignItems: lays.alignItems }}>{children}</View>;
}

/** Columns of one width. (React Native has no grid: how wide they are is worked out once it is known how wide all of it is.) */
function Grid({ boxed, body, kids }: { boxed: Boxed; body: Block; kids: readonly Block[] }): ReactNode {
  const around = useContext(Here), [wide, setWide] = useState(0), { base } = boxed, gap = base.gap ?? 0, room = wide - (base.paddingLeft ?? 0) - (base.paddingRight ?? 0) - 2 * (base.borderWidth ?? 0);
  const many = beside(body.columns, body.minColumn, gap, room);
  // (A hair less, or what is rounded up has the last one go below.)
  const column = room > 0 ? (room - gap * (many - 1)) / many - 0.01 : undefined, here = useMemo<Here>(() => ({ ...around, column }), [around, column]);
  const by = useScrolled();
  if (kids.length <= FEW || !by) return <Here.Provider value={here}><Box {...boxed} lays="row" base={{ ...base, flexWrap: "wrap" }} size={setWide}>{column ? all(kids, "grid") : null}</Box></Here.Provider>;
  const lines = Array.from({ length: Math.ceil(kids.length / many) }, (_, i) => kids.slice(i * many, (i + 1) * many));
  return <Here.Provider value={here}><Box {...boxed} size={setWide}>{column ? <Many names={which(lines.map(([first]) => first ?? NOTHING))} gap={gap} draw={(at) => <View pointerEvents="box-none" style={{ flexDirection: "row", gap, alignItems: base.alignItems }}>{all(lines[at]!, "grid")}</View>} /> : null}</Box></Here.Provider>;
}

/** What the cells of a table go by: how wide each is, or nothing yet, and then each says how wide it would like to be. */
interface Columns { widths?: (number | undefined)[]; align: unknown[]; /** The row that stays in sight. */ head?: Block; notes: { cells: Map<string, number[]>; gap: number; beside: number } }
/** Rows whose cells stand in columns. All of it is laid out twice, before anybody sees it, whenever its rows are others or it has another width. */
function Table({ boxed, body }: { boxed: Boxed; body: Block }): ReactNode {
  const around = useContext(Here), rows = list(body.rows), says = list(body.columns), [wide, setWide] = useState(0), [known, setKnown] = useState<{ rows: unknown; wide: number; widths: (number | undefined)[] }>();
  const widths = known && known.rows === body.rows && known.wide === wide ? known.widths : undefined;
  const mine = useMemo<Columns>(() => ({ widths, align: says.map((one) => one?.align), head: body.header ? rows[0] : undefined, notes: { cells: new Map(), gap: 0, beside: 0 } }), [widths, body]), here = useMemo<Here>(() => ({ ...around, columns: mine }), [around, mine]);
  const by = useScrolled(), names = useMemo(() => which(rows), [body.rows]), longest = useMemo(() => (rows.length > FEW ? most(rows, says.length) : []), [body.rows]);
  useLayoutEffect(() => {
    if (widths || !wide) return;
    const { cells, gap, beside } = mine.notes, all = [...cells.values()];
    setKnown({ rows: body.rows, wide, widths: columns(says.map((one) => one?.rank), says.map((_, i) => Math.max(0, ...all.map((row) => row[i] ?? 0))), gap, wide - beside) });
  });
  return <Here.Provider value={here}><Box {...boxed} size={setWide}>{rows.length > FEW && by
    // (Of many only some are drawn, and beside them, until the columns are known, the row that has the most to say in each.)
    ? <Many names={names} gap={boxed.base.gap ?? 0} stays={widths ? (body.header ? [0] : []) : longest} draw={(at) => <Left block={rows[at]!}><One block={rows[at]!} up="table" at={names[at]!} /></Left>} />
    : all(rows, "table")}</Box></Here.Provider>;
}
/** Which rows have the longest words in some column, and the first. */
function most(rows: readonly Block[], columns: number): number[] {
  const all = new Set([0]), long = (one: any): number => (one && typeof one === "object" ? Object.entries(one).reduce((sum, [word, it]) => sum + (word === "style" ? 0 : long(it)), 0) : typeof one === "string" || typeof one === "number" ? String(one).length : 0);
  for (let i = 0; i < columns; i++) { let is = 0, at = 0; rows.forEach((row, n) => { const now = long(within(row)[i]); if (now > is) [is, at] = [now, n]; }); all.add(at); }
  return [...all].sort((a, b) => a - b);
}
/** `stands`: where in its row, if not where all of them are. */
function Cell({ at, row, columns: { widths, align, notes }, base, stands, children }: { at: number; row: string; columns: Columns; base: Record<string, any>; stands?: string; children: ReactNode }): ReactNode {
  const ref = useRef<ComponentRef<typeof View>>(null);
  useSize(ref, widths ? undefined : (width) => { const all = notes.cells.get(row) ?? []; all[at] = Math.ceil(width); notes.cells.set(row, all); notes.gap = base.gap ?? 0; notes.beside = (base.paddingLeft ?? 0) + (base.paddingRight ?? 0) + 2 * (base.borderWidth ?? 0); });
  if (widths && widths[at] === undefined) return null;
  return <View ref={ref} pointerEvents="box-none" style={{ flexDirection: "row", flexShrink: 0, width: widths?.[at], alignSelf: stands as ViewStyle["alignSelf"], justifyContent: base_(align[at]) as ViewStyle["justifyContent"] }}>{children}</View>;
}

const OUTSIDE = /^(width|height|(min|max)(Width|Height)|margin\w+|flex\w+|alignSelf|position|left|top|right|bottom|background\w+|border\w+|opacity|zIndex|boxShadow|aspectRatio)$/;
function Scroll({ boxed, body, up }: { boxed: Boxed; body: Block; up: string }): ReactNode {
  const around = useContext(Here), { stage } = around, { base, says } = boxed, kids = useMemo(() => list(body.children), [body.children]), across = body.direction === "row", ref = useRef<ComponentRef<typeof ScrollView>>(null), content = useRef<ComponentRef<typeof View>>(null), [room, setRoom] = useState(0), [long, setLong] = useState(0);
  const name = typeof body.name === "string" ? stage.named(body.name) : undefined, [own] = useState(() => new Animated.Value(0)), it = name ? stage.moving(name) : undefined, raw = it?.raw ?? own;
  const scroll = useMemo(() => new Scrolled(raw, across), [raw, across]), [wide, setWide] = useState<{ of: unknown; is: number }>();
  // (Where it is as wide as what is in it, that is known before a share of it is: it is laid out once without any.)
  const hugs = across && up === "row" && base.width === undefined && !base.flexGrow && kids.some((one) => typeof one?.style?.width === "string"), known = !hugs || wide?.of === kids;
  const sight = across ? (known ? Math.max(0, room - (base.paddingLeft ?? 0) - (base.paddingRight ?? 0) - 2 * (base.borderWidth ?? 0)) : 0) : undefined, here = useMemo<Here>(() => ({ ...around, scroll, sight }), [around, scroll, room, sight]);
  scroll.room = room; useEffect(() => scroll.begins(), [scroll]);
  // (Where a row is that is scrolled in here says nothing of where the page is.)
  useLayoutEffect(() => { if (!across && content.current) around.page?.sticks.add(content.current); });
  useLayoutEffect(() => { scroll.content.current = content.current; scroll.by = (more) => ref.current?.scrollTo({ [across ? "x" : "y"]: scroll.far + more, animated: false }); });
  const moves = useMemo(() => Animated.event([{ nativeEvent: { contentOffset: across ? { x: raw } : { y: raw } } }], { useNativeDriver: true }), [raw, across]);
  const far = long - room, unit = body.ofAll ? far : body.ofSize ? room : 1;
  useEffect(() => {
    if (!it || !room || !long) return;
    it.sized(unit);
    it.to = (to) => { const at = to * unit; ref.current?.scrollTo(across ? { x: at } : { y: at }); };
    // (What cannot be scrolled is nowhere on its way: then nobody needs a dot for that.)
    if (stage.panel.given(name!) === undefined && (far > 1 || !body.ofAll)) stage.panel.put(name!, 0);
  }, [it, room, long, unit]);
  const laid = useSize(ref as any, (width, height) => { setRoom(across ? width : height); if (!known && width) setWide({ of: kids, is: width }); });
  useSize(content, (width, height) => setLong(across ? width : height));
  // Nothing says how high it is, so it is as high as what is in it, and has nothing to scroll by itself.
  if (!across && base.height === undefined && base.maxHeight === undefined && !base.flexGrow && (base.top === undefined || base.bottom === undefined)) return <Box {...boxed}><Lots blocks={kids} gap={base.gap} align={base.alignItems} more={body.more} /></Box>;
  const outside: Record<string, any> = {}, inside: Record<string, any> = {};
  for (const word in base) (OUTSIDE.test(word) ? outside : inside)[word] = base[word];
  if (hugs && known) outside.flexBasis = wide!.is;
  const step = kids[0]?.[Object.keys(kids[0]).find((word) => kids[0]![word]?.children) ?? ""] && number(kids[0]!.style?.width) ? kids[0]!.style.width + (base.gap ?? 0) : undefined;
  return (
    <Here.Provider value={here}>
      <Animated.ScrollView {...says} ref={ref} innerViewRef={content} horizontal={across} showsHorizontalScrollIndicator={false} showsVerticalScrollIndicator={false} keyboardShouldPersistTaps="handled" nestedScrollEnabled
        onScroll={moves} scrollEventThrottle={1} onLayout={laid} onContentSizeChange={(width, height) => { setLong(across ? width : height); scroll.grows(); }}
        snapToInterval={body.snap ? step : undefined} pagingEnabled={!!body.snap && !step} decelerationRate={body.snap ? "fast" : "normal"} style={[{ flexGrow: 0 }, outside]} contentContainerStyle={inside}>
        <Lots blocks={kids} across={across} gap={base.gap} align={base.alignItems} more={body.more} />
      </Animated.ScrollView>
    </Here.Provider>
  );
}

/** What lies over the whole screen. Somebody who wants to get out of it presses beside it, or goes back: what it says of that is done, and it goes when its `show` says so. */
function Over({ boxed, close, children }: { boxed: Boxed; close?: Block; children: ReactNode }): ReactNode {
  const { stage } = useContext(Here), closes = (): void => { if (close) void stage.does(close); };
  // (Not over a question of the app's or the device's: what opens meanwhile waits until that is answered. What was open already is under it.)
  const asked = useSyncExternalStore(useMemo(() => stage.hears([ASKED]), [stage]), () => stage.panel.asked()), open = useRef(false);
  open.current ||= !asked;
  if (!open.current) return null;
  return (
    // (In a view with no height: it stands over the page, and nobody reads the page there.)
    <View style={{ position: "absolute" }}><Modal transparent visible animationType="none" onRequestClose={closes} statusBarTranslucent navigationBarTranslucent supportedOrientations={["portrait", "landscape"]}>
      <GestureHandlerRootView {...boxed.says} accessibilityViewIsModal style={[{ flex: 1, flexDirection: "row" }, boxed.base]}>
        <Pressable accessible={false} onPress={closes} style={StyleSheet.absoluteFill} />
        {children}
      </GestureHandlerRootView>
    </Modal></View>
  );
}

const SIZES = [320, 640, 1280];
function Picture({ boxed, body }: { boxed: Boxed; body: Block }): ReactNode {
  const { stage } = useContext(Here), { width } = useWindowDimensions(), [ratio, setRatio] = useState<number>(), { base } = boxed, { source = "", fit } = body, { media = "", host = "", says } = stage.around;
  const wanted = (number(base.width) ? base.width : width) * PixelRatio.get(), at = /^(https?:|data:image\/)/.test(source) ? source : source.startsWith("/") ? host + source : `${media.startsWith("/") ? host : ""}${media}/${source}-${SIZES.find((one) => one >= wanted) ?? 1280}.webp`;
  // (How high it is nobody said: it is as its own width and height are to each other.)
  const open = base.position !== "absolute" && base.height === undefined && base.aspectRatio === undefined;
  return (
    <Box {...boxed} base={{ overflow: "hidden", ...(open ? { aspectRatio: ratio ?? 1 } : undefined), ...base }}>
      <Image accessible={false} source={{ uri: at, ...(says && at.startsWith(`${host}/`) ? { headers: says } : undefined) }} resizeMode={fit === "contain" ? "contain" : fit === "fill" ? "stretch" : "cover"} onLoad={({ nativeEvent }) => { const { width: w, height: h } = nativeEvent.source; if (open && w && h) setRatio(w / h); }} style={StyleSheet.absoluteFill} />
    </Box>
  );
}

function Shape({ boxed, body, style, fills }: { boxed: Boxed; body: Block; style: Style; fills: boolean }): ReactNode {
  const { palette } = useContext(Here), { base } = boxed, [x, y, w, h] = list(body.viewBox).map(Number) as [number, number, number, number], { d, fit, from = 0, to = 1 } = body, all = from || to !== 1 ? long(String(d)) : 0;
  const sized = fills || (base.width !== undefined && base.height !== undefined) ? undefined : base.width === undefined && base.height === undefined ? { width: w, height: h } : { aspectRatio: w / h };
  return (
    <Box {...boxed} base={{ ...sized, ...base }}>
      <Svg width="100%" height="100%" viewBox={`${x} ${y} ${w} ${h}`} preserveAspectRatio={fit === "fill" ? "none" : fit === "cover" ? "xMidYMid slice" : "xMidYMid meet"}>
        <Path d={d} fill={palette.color(style.fill) ?? "none"} stroke={palette.color(style.stroke)} strokeWidth={number(style.strokeWidth) ? style.strokeWidth : 1} 
          // (Of a line that is not there yet, a round end would be a dot.)
          strokeLinecap={["round", "square"].includes(style.strokeLinecap) && to > from ? style.strokeLinecap : "butt"} strokeDasharray={all ? [Math.max(0, to - from) * all, all] : undefined} strokeDashoffset={all ? -from * all : undefined} />
      </Svg>
    </Box>
  );
}
