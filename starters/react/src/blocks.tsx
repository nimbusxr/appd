/** @jsxRuntime automatic */
// (Said here because this file is built where no tsconfig.json counts: in node_modules.)
// Blocks in a React page: what a component draws itself (@nimbusxr/appd-web/blocks), among the pieces this library draws, and the other way round.
import { useLayoutEffect, useMemo, useReducer, useRef, useState } from "react";
import { createPortal } from "react-dom";
import type { Panel, Piece } from "@nimbusxr/appd-web";
import { draw, end, type Block, type PieceView } from "@nimbusxr/appd-web/blocks";
import { PieceOf, useApp } from "./index.tsx";

/** Blocks of a panel's, wherever a piece has some. A `piece` among them is drawn by whatever draws that kind elsewhere. */
export function Blocks({ blocks, panel }: { blocks: readonly Block[]; panel: Panel }) {
  const { app, look, go } = useApp(), at = useRef<HTMLDivElement>(null), [, again] = useReducer((n: number) => n + 1, 0), [inside] = useState(() => new Map<HTMLElement, Piece>());
  const pieces = useMemo(() => ({ ...Object.fromEntries(Object.keys(look.components).map((name): [string, PieceView] => [name, (el, { says }) => {
    if (inside.get(el)?.[name] !== says || !inside.has(el)) { inside.set(el, { [name]: says } as Piece); again(); }
    return () => { inside.delete(el); again(); };
  }])), ...look.pieces }), [look]);
  const { media, theme } = app.view.shell;
  useLayoutEffect(() => draw(at.current!, blocks, panel, { pieces, media, theme, go, href: (to) => app.href(to), tell: (why) => app.tell("refused", why) }), [blocks, panel, pieces, media, theme, go]);
  useLayoutEffect(() => { const el = at.current!; return () => end(el); }, []);
  return <><div ref={at} />{[...inside].map(([el, piece]) => createPortal(<PieceOf piece={piece} panel={panel} />, el))}</>;
}
