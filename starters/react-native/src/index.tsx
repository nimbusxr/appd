// A whole app for one application, by the address of its shell. It names no screen: what is on them, and which there are, its components say.
//
//   AppRegistry.registerComponent("library", () => () => <AppdScreens at="https://library.example/library/main/desk" />);
import { App, BlockScreen, development, led, owner, Palette, phone, remember, themed, useApp, useScreen, was, type BlockScreenProps, type NodeLibrary, type Place } from "@nimbusxr/appd-react-native";
import { useCallback, useEffect, useMemo, useRef, useState, type ReactNode } from "react";
import { ActivityIndicator, BackHandler, Linking, StatusBar, StyleSheet, Text, useColorScheme, View } from "react-native";
import { SafeAreaProvider, useSafeAreaInsets } from "react-native-safe-area-context";
import { ScreenStack, ScreenStackItem } from "react-native-screens";
import { agree } from "./agree.ts";
import { Code } from "./code.tsx";

/** What is said where the application says nothing of its own. */
export const WORDS = {
  missing: "There is nothing here", notAnAddress: "That is not a screen's address", away: "This needs a connection",
  offline: "Offline. This device goes on working.", offlineWaiting: (n: number) => `Offline. ${n} ${n === 1 ? "change" : "changes"} will be sent when you are back.`, unapplied: (n: number) => `${n} ${n === 1 ? "change" : "changes"} made offline could not be applied.`,
  done: "", refused: "That did not work", kept: "Kept on this device. It is sent as soon as there is a connection.", waiting: "One moment…", asks: "One moment…", unreachable: "Could not connect. Try again.", read: "Read", unread: "That code could not be read",
  denied: "Only the owner of this device can do that", unasked: "This app has no way to ask for that, so nothing was done",
  agrees: "I agree", notNow: "Not now",
};
/** What an app has without asking for it. One of its own under the same name is there instead. */
const PIECES = { code: Code };

/** What is pressed first is black on white, and white on black, where the application has no colour of its own for that. */
const THEME = { accent: "light-dark(#111111, #f4f3f0)" };

const apps = new Map<string, App>();
/** One for each address, for as long as the app runs, whatever becomes of the view. */
function app(at: string, node?: NodeLibrary, back?: string): App { let it = apps.get(at); if (!it) { apps.set(at, it = new App(phone(at, node, back))); it.owner = owner; } return it; }

export interface AppdScreensProps {
  /** Where the application's shell is, as a browser would open it. */
  at: string;
  /** For an app that goes on with no connection: `linked`, of `@nimbusxr/appd-react-native-node`. */
  node?: NodeLibrary;
  /** What draws a `piece` that a component places, by its name, beside `code`, which holds a text up for another device's camera. */
  pieces?: BlockScreenProps["pieces"];
  words?: Partial<typeof WORDS>;
  /** How somebody is asked whether they agree to what this device is to sign for them, over everything else on the screen. */
  agree?: (sentence: string) => Promise<boolean>;
  /** Where somebody comes back to whom a button had led to an address outside. Left out, "<the app's id>:/back", for which there is nothing to set up. */
  back?: string;
}
/** A link opens the screen it names, whether the app is open or not (`led` in the SDK says what one may say). The app claims a scheme for that, or a
 *  domain, in its Info.plist and in its AndroidManifest.xml.
 *
 *  Android ends an app that is out of sight when it needs the room, and people do not know that: whoever comes back is where they were, and the link that
 *  the app was opened with that time is not opened once more. */
export function AppdScreens({ at: first, node, pieces, words, agree: asks, back }: AppdScreensProps): ReactNode {
  const [at, setAt] = useState(first), its = app(at, node, back), [places, setPlaces] = useState<Place[]>([]), view = useApp(its), { shell, link, notice } = view, dark = useColorScheme() === "dark";
  const palette = useMemo(() => new Palette(themed(shell, THEME), dark), [shell, dark]), says = useMemo(() => ({ ...WORDS, ...words }), [words]), all = useMemo(() => ({ ...PIECES, ...pieces }), [pieces]);
  const go = useCallback((place: Place) => setPlaces((was) => (place === its.home || its.href(place) === its.href(its.home) ? [] : was.at(-1) === place ? was : [...was, place])), [its]);
  its.onGo = go;
  its.agree = asks ?? agree({ yes: says.agrees, no: says.notNow });
  // (The way back of an Android phone. On an iPhone nobody calls this: a page is pushed aside there.)
  useEffect(() => { const back = BackHandler.addEventListener("hardwareBackPress", () => { setPlaces((was) => was.slice(0, -1)); return places.length > 0; }); return () => back.remove(); }, [places]);
  const [told, tells] = useState({ words: "", stays: false, bad: false });
  useEffect(() => tells({ words: notice ? notice.said || says[notice.what] : "", stays: notice?.what === "waiting", bad: !!notice && !["done", "kept", "read"].includes(notice.what) }), [notice, says]);
  // (That it takes a moment longer is so until it is answered.)
  useEffect(() => { const over = told.words && !told.stays ? setTimeout(() => tells({ words: "", stays: false, bad: false }), told.bad ? 6000 : 4000) : undefined; return () => clearTimeout(over); }, [told]);
  const follows = (link?: string | null): void => {
    const to = link ? led(link, at, development()) : undefined;
    if (!to) { if (link) tells({ words: says.notAnAddress, stays: false, bad: true }); return; }
    const next = app(to.at, node, back), place = next.place(next.href(to.place));
    if (next === its) return go(place);
    setAt(to.at); setPlaces(place === next.home ? [] : [place]);
  };
  const latest = useRef(follows); latest.current = follows;
  // Nothing is shown before it is known where somebody was, which takes a moment. What they see first is on its way meanwhile.
  const [begun, setBegun] = useState(false), [foot, setFoot] = useState(0);
  useEffect(() => {
    its.screen(its.home);
    void was().then(async (kept) => {
      const [there, ...before] = (kept ? JSON.parse(kept) : []) as [string?, ...Place[]];
      if (there && (there === first || development())) { setAt(there); setPlaces(before); } else latest.current(await Linking.getInitialURL());
      setBegun(true);
    });
    const heard = Linking.addEventListener("url", ({ url }) => latest.current(url)); return () => heard.remove();
  }, []);
  useEffect(() => { if (begun) remember(JSON.stringify([at, ...places])); }, [begun, at, places]);
  const paper = palette.color("paper"), ink = palette.color("ink"), line = link.down ? (link.waiting ? says.offlineWaiting(link.waiting) : says.offline) : link.unapplied ? says.unapplied(link.unapplied) : "";
  return (
    <SafeAreaProvider style={{ backgroundColor: paper }}>
      <StatusBar barStyle={dark ? "light-content" : "dark-content"} />
      <ScreenStack style={StyleSheet.absoluteFill}>
        {(begun ? [its.home, ...places] : []).map((place, i) => (
          <ScreenStackItem key={`${i} ${place}`} screenId={`${i} ${place}`} activityState={2} style={StyleSheet.absoluteFill} contentStyle={{ backgroundColor: paper }} onDismissed={() => setPlaces((was) => was.slice(0, i - 1))}
            headerConfig={{ title: i ? "" : shell.brand ?? "", color: ink, titleColor: ink, backgroundColor: paper, hideShadow: true, backButtonDisplayMode: "minimal" }}>
            <One app={its} place={place} pieces={all} go={go} says={says} palette={palette} foot={line ? foot : 0} />
            <Line words={line} palette={palette} high={setFoot} />
          </ScreenStackItem>
        ))}
      </ScreenStack>
      <Told words={told.words} palette={palette} over={line ? 36 : 0} />
    </SafeAreaProvider>
  );
}
function One({ says, palette, foot, ...its }: Omit<BlockScreenProps, "empty"> & { says: typeof WORDS; palette: Palette; foot: number }): ReactNode {
  const { bottom } = useSafeAreaInsets(), { state } = useScreen(its.app, its.place);
  const empty = (): ReactNode => <View style={{ padding: 40, alignItems: "center" }}>{state === "opening" ? <ActivityIndicator color={palette.color("soft")} /> : <Text style={{ fontSize: 20, fontWeight: "700", textAlign: "center", color: palette.color("ink") }}>{state === "missing" ? says.missing : state === "away" ? says.away : ""}</Text>}</View>;
  // (It goes on under what is said of the connection, and can be scrolled as much further.)
  return <BlockScreen {...its} theme={THEME} bottom={foot || bottom} empty={empty} />;
}
/**
 * How it stands with the connection: at the foot of the page, and nothing moves for it. What somebody is about to press stays where it is, and is still
 * pressed where this has just come over it. It lets a finger through at first, since one that was on its way already is for what was there before: half a
 * second is longer than a finger takes from where somebody looks to where they press.
 */
function Line({ words, palette, high }: { words: string; palette: Palette; high: (height: number) => void }): ReactNode {
  const { bottom } = useSafeAreaInsets(), [settled, settle] = useState(false), there = !!words;
  useEffect(() => {
    if (!there) return;
    const soon = setTimeout(() => settle(true), 500);
    return () => { clearTimeout(soon); settle(false); };
  }, [there]);
  return words ? <View pointerEvents={settled ? "auto" : "none"} onLayout={({ nativeEvent: { layout } }) => high(layout.height)} style={{ position: "absolute", left: 0, right: 0, bottom: 0 }}><Text accessibilityRole="alert" accessibilityLiveRegion="polite" style={{ paddingHorizontal: 16, paddingTop: 8, paddingBottom: 8 + bottom, fontSize: 13, fontWeight: "500", backgroundColor: palette.color("ink"), color: palette.color("paper") }}>{words}</Text></View> : null;
}
/** What became of what was pressed, for a moment, at the lower edge. */
function Told({ words, palette, over }: { words: string; palette: Palette; over: number }): ReactNode {
  const { bottom } = useSafeAreaInsets();
  if (!words) return null;
  return (
    <View pointerEvents="none" style={{ position: "absolute", left: 16, right: 16, bottom: bottom + 16 + over, alignItems: "center" }}>
      <Text accessibilityRole="alert" accessibilityLiveRegion="polite" style={{ overflow: "hidden", borderRadius: 14, paddingHorizontal: 16, paddingVertical: 12, fontSize: 15, backgroundColor: palette.color("ink"), color: palette.color("paper") }}>{words}</Text>
    </View>
  );
}
