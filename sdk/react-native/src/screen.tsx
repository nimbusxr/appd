// A screen of an application's, by its place: its panels one below the other, as its components say them now.
import type { App, Place, ScreenView } from "@nimbusxr/appd-web";
import type { Theme } from "@nimbusxr/appd-web/blocks/look";
import { number } from "@nimbusxr/appd-web/blocks/says";
import { useEffect, useLayoutEffect, useMemo, useRef, useState, useSyncExternalStore, type ComponentRef, type ReactNode } from "react";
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
  const view = useScreen(app, place), { shell } = useApp(app), [moving] = useState(() => new Moving()), [page] = useState(() => new Scrolled(moving.raw, false)), ref = useRef<ComponentRef<typeof ScrollView>>(null), { gap = 0, padding = 0, panels, state } = view;
  const { media } = shell, around = useMemo<Around>(() => ({ pieces, go: go ?? app.onGo, media, theme: themed(shell, theme), host: /^[a-z]+:\/\/[^/]*/i.exec(app.device.address())?.[0], says: (app.device as Phone).says, tell: (why) => app.tell("refused", why), top: moving, page }), [app, pieces, go, media, shell, theme, moving, page]);
  const moves = useMemo(() => Animated.event([{ nativeEvent: { contentOffset: { y: moving.raw } } }], { useNativeDriver: true }), [moving]);
  useEffect(() => page.begins(), [page]);
  useLayoutEffect(() => { page.by = (more) => ref.current?.scrollTo({ y: page.far + more, animated: false }); });
  return (
    <GestureHandlerRootView style={{ flex: 1 }}><Animated.ScrollView ref={ref} innerViewRef={page.content} onLayout={({ nativeEvent: { layout } }) => { page.room = layout.height; page.grows(); }} onContentSizeChange={() => page.grows()} onScroll={moves} scrollEventThrottle={1} keyboardShouldPersistTaps="handled" automaticallyAdjustKeyboardInsets contentContainerStyle={{ gap, padding, paddingTop: padding + top, paddingBottom: padding + bottom }}>
      {panels.length ? panels.map((panel, i) => (
        // One that goes to the edge of the screen has none of the room that the others have around them.
        <View key={panel.key} style={panel.edge && number(padding) ? { marginHorizontal: -padding, marginTop: i ? 0 : -padding, marginBottom: i === panels.length - 1 ? -padding : 0 } : undefined}>
          <Blocks blocks={panel.pieces.flatMap((piece) => piece.blocks ?? [])} panel={panel} around={around} />
        </View>
      )) : empty?.(state)}
    </Animated.ScrollView></GestureHandlerRootView>
  );
}
