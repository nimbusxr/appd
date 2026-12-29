// A screen of an application's, by its place: its panels one below the other, as its components say them now.
import type { App, Panel, Place, ScreenView } from "@nimbusxr/appd-web";
import type { Theme } from "@nimbusxr/appd-web/blocks/look";
import { number } from "@nimbusxr/appd-web/blocks/says";
import { reads, stays, type Drawn, type Stands } from "@nimbusxr/appd-web/stays";
import { Component, useEffect, useLayoutEffect, useMemo, useRef, useState, useSyncExternalStore, type ComponentRef, type ReactNode } from "react";
import { Animated, View, type ScrollView } from "react-native";
import { GestureHandlerRootView } from "react-native-gesture-handler";
import { Blocks } from "./blocks.tsx";
import type { Phone } from "./device.ts";
import { Scrolled } from "./scrolled.tsx";
import { Moving, type Around } from "./stage.ts";

/** What there is at a place, as it is now. */
export function useScreen(app: App, place: Place): ScreenView { const screen = app.screen(place); return useSyncExternalStore((tell) => screen.subscribe(tell), () => screen.view); }
/** What there is to say of the application. */
export function useApp(app: App): App["view"] { return useSyncExternalStore((tell) => app.subscribe(tell), () => app.view); }

/** The words for colours and letters as an application says them, and `under` them what holds where it says nothing. */
export const themed = ({ accent, theme }: Record<string, any>, under?: Theme): Theme => ({ ...under, ...(accent ? { accent } : undefined), ...theme });

/** Is asked right before the panels are drawn that a screen has now. It draws nothing. */
class Before extends Component<{ panels: readonly Panel[]; looks: () => void }> {
  getSnapshotBeforeUpdate({ panels }: { panels: readonly Panel[] }): null { if (panels !== this.props.panels) this.props.looks(); return null; }
  componentDidUpdate(): void {}
  render(): ReactNode { return null; }
}
type Its = Drawn & { readonly isConnected: boolean };

export interface BlockScreenProps extends Pick<Around, "pieces" | "go"> {
  app: App; place: Place;
  /** What the words of its theme are where the application does not say. */
  theme?: Theme;
  /** How much of its upper and its lower edge lies under something else. */
  top?: number; bottom?: number;
  /** What is there while there are no panels, by what the screen's `state` is. */
  empty?: (state: ScreenView["state"]) => ReactNode;
}
export function BlockScreen({ app, place, pieces, go, theme, top = 0, bottom = 0, empty }: BlockScreenProps): ReactNode {
  const view = useScreen(app, place), { shell } = useApp(app), [moving] = useState(() => new Moving()), [page] = useState(() => new Scrolled(moving.raw, false)), ref = useRef<ComponentRef<typeof ScrollView>>(null), { gap = 16, padding = 16, panels, state } = view;
  const { media } = shell, around = useMemo<Around>(() => ({ pieces, go: go ?? app.onGo, media, theme: themed(shell, theme), host: /^[a-z]+:\/\/[^/]*/i.exec(app.device.address())?.[0], says: (app.device as Phone).says, tell: (why) => app.tell("refused", why), top: moving, page }), [app, pieces, go, media, shell, theme, moving, page]);
  const moves = useMemo(() => Animated.event([{ nativeEvent: { contentOffset: { y: moving.raw } } }], { useNativeDriver: true }), [moving]);
  useEffect(() => page.begins(), [page]);
  const views = useRef(new Map<string, ComponentRef<typeof View>>()), was = useRef<Stands>(new Map()), gone = useRef<[number, number][]>([]);
  // How long the page is, as the device said last, and how far down it is to be, until it is.
  const long = useRef(0), wants = useRef<number>(undefined), far = (): number => wants.current ?? page.far;
  useLayoutEffect(() => { page.by = (more, at) => {
    if (at !== undefined) gone.current.push([at, more]);
    const to = page.far = Math.max(0, far() + more), waits = wants.current !== undefined; ref.current?.scrollTo({ y: to, animated: false });
    // (Android scrolls before it lays out what is new, and only as far as the page went until then. For what lies past that it is asked once more when
    // that is done: the first frame that is asked for may still come before it, the second does not.)
    if (waits || to + page.room > long.current) wants.current = to;
    if (!waits && wants.current !== undefined) requestAnimationFrame(() => requestAnimationFrame(() => { ref.current?.scrollTo({ y: page.far = far(), animated: false }); wants.current = undefined; }));
  }; });
  // What somebody reads in the panel that goes on above what is in view, and how far down in that it was.
  const read = useRef<{ it: Its; panel: Its; at: number }>(undefined), within = (it: Its, panel: Its): number => it.getBoundingClientRect().top - panel.getBoundingClientRect().top;
  const looks = (): void => {
    const content = page.content.current as unknown as Its | null, edge = content && far() > 0 ? content.getBoundingClientRect().top + far() : 0;
    const panel = edge ? ([...views.current.values()] as unknown as Its[]).find((one) => { const { top, bottom } = one.getBoundingClientRect(); return top < edge && bottom > edge; }) : undefined, it = panel && (reads(panel, edge, (one) => page.sticks.has(one)) as Its | undefined);
    read.current = it && { it, panel, at: within(it, panel) };
  };
  // Where each panel is now, before anybody sees it: what somebody looks at stays where it is.
  const stand = (): void => {
    const content = page.content.current, now = new Map<string, readonly [number, number]>(); if (!content) return;
    for (const [name, view] of views.current) view.measureLayout(content, (_x, y, _width, height) => now.set(name, [y, y + height]));
    const had = read.current, inside = had?.it.isConnected && had.panel.isConnected ? within(had.it, had.panel) - had.at : undefined;
    const by = stays(was.current, now, far(), page.room, gone.current, inside); was.current = now; gone.current = []; read.current = undefined;
    if (Math.abs(by) >= 1) page.by!(by);
  };
  useLayoutEffect(stand);
  return (
    <GestureHandlerRootView style={{ flex: 1 }}><Animated.ScrollView ref={ref} innerViewRef={page.content} onLayout={({ nativeEvent: { layout } }) => { page.room = layout.height; page.grows(); }} onContentSizeChange={(_, height) => { page.grows(); stand(); long.current = height; }} onScroll={moves} scrollEventThrottle={1} keyboardShouldPersistTaps="handled" automaticallyAdjustKeyboardInsets contentContainerStyle={{ gap, padding, paddingTop: padding + top, paddingBottom: padding + bottom }}>
      {panels.length ? panels.map((panel, i) => (
        // One that goes to the edge of the screen has none of the room that the others have around them.
        <View key={panel.key} ref={(it) => { if (it) views.current.set(panel.key, it); else views.current.delete(panel.key); }} style={panel.edge && number(padding) ? { marginHorizontal: -padding, marginTop: i ? 0 : -padding, marginBottom: i === panels.length - 1 ? -padding : 0 } : undefined}>
          <Blocks blocks={panel.pieces.flatMap((piece) => piece.blocks ?? [])} panel={panel} around={around} />
        </View>
      )) : empty?.(state)}
      <Before panels={panels} looks={looks} />
    </Animated.ScrollView></GestureHandlerRootView>
  );
}
