import { AsTallAsWide, type Told } from "@nimbusxr/appd-react-native";
import { useMemo, useRef, type ComponentRef, type ReactNode } from "react";
import { Pressable, processColor, StyleSheet, View } from "react-native";
import Svg, { Path } from "react-native-svg";
import Scene, { Commands } from "./AppdSceneNativeComponent.ts";
import { heard, known } from "./things.ts";

/**
 * Things in three dimensions, for the name `scene` or any other: `pieces={{ scene: SolidScene }}`. What it is told is in `starters/pieces/scene.schema.json`:
 * boxes, spheres, cylinders, outlines pulled up, lines, and blocks that stand on a place.
 *
 * One finger that begins sideways turns it, and one that begins up or down scrolls the page; two come closer. What has a `key` can be pressed, and what
 * has a `label` too is a button for whoever goes by ear. It is the view of the SDKs for the iPhone and for Android, which draws when something changed and
 * not otherwise. Where it cannot, the `fallback` is there.
 */
export function SolidScene({ says, happened, value, cannot, draw, color }: Told): ReactNode {
  const view = useRef<ComponentRef<typeof Scene>>(null), things = useMemo(() => known(says?.things), [says?.things]);
  const name = typeof says?.name === "string" && says.name ? says.name : undefined, chosen = name === undefined ? undefined : value(name);
  const colors = Object.fromEntries(["line", says?.chosen, ...things.map((one) => one?.color)].filter((word) => typeof word === "string").map((word) => [word, processColor(color(word)) ?? 0]));
  const presses = (key: unknown): void => happened("pressed", name === undefined ? {} : { [name]: String(key) });
  const stands = things.flatMap((one, n) => (one && (one.block || heard(one)) ? [n] : [])), labels = says?.view?.labels;
  return (
    <AsTallAsWide>
      <Scene ref={view} style={StyleSheet.absoluteFill} scene={says} colors={colors} chosen={chosen === undefined || chosen === null ? undefined : String(chosen)} stands={stands}
        onPressed={({ nativeEvent }) => presses(nativeEvent.key)} onCannot={cannot}>
        {stands.map((n) => {
          const one = things[n]!, is = one.key === undefined ? `#${n}` : String(one.key);
          return one.block ? <View key={`block ${is}`} collapsable={false} pointerEvents="box-none" style={at.foot}>{draw([one.block], true)}</View>
            // (A finger is on the thing itself. This is what is heard of it.)
            : <View key={is} collapsable={false} pointerEvents="none" style={at.heard} accessible accessibilityRole="button" accessibilityLabel={one.label} accessibilityState={{ selected: String(one.key) === String(chosen) }}
                accessibilityActions={ACTIVATE} onAccessibilityAction={() => presses(one.key)} />;
        })}
      </Scene>
      <View pointerEvents="box-none" style={at.ways}>
        {WAYS.filter(([word]) => typeof labels?.[word] === "string" && labels[word]).map(([word, path, turn, tilt, near]) => (
          <Pressable key={word} accessibilityRole="button" accessibilityLabel={labels[word]} onPress={() => { if (view.current) Commands.goes(view.current, turn, tilt, near); }} style={at.way}>
            <View style={[StyleSheet.absoluteFill, { backgroundColor: color("paper"), borderRadius: 22, opacity: 0.86 }]} />
            <Svg width={20} height={20} viewBox="0 0 24 24"><Path d={path} stroke={color("ink")} strokeWidth={2} strokeLinecap="round" fill="none" /></Svg>
          </Pressable>
        ))}
      </View>
    </AsTallAsWide>
  );
}
const ACTIVATE = [{ name: "activate" }];
const WAYS: readonly (readonly [string, string, number, number, number])[] = [
  ["left", "M15 5L8 12L15 19", 20, 0, 1], ["right", "M9 5L16 12L9 19", -20, 0, 1], ["up", "M5 15L12 8L19 15", 0, 12, 1], ["down", "M5 9L12 16L19 9", 0, -12, 1],
  ["closer", "M12 5V19M5 12H19", 0, 0, 1.4], ["further", "M5 12H19", 0, 0, 1 / 1.4],
];
const at = StyleSheet.create({
  // (From the upper left corner the view moves them to where they stand: a block has the middle of its lower edge there, and may be as large as all of the view.)
  foot: { position: "absolute", left: "-50%", top: "-100%", width: "100%", height: "100%", alignItems: "center", justifyContent: "flex-end" },
  heard: { position: "absolute", left: -24, top: -24, width: 48, height: 48 },
  ways: { position: "absolute", right: 8, bottom: 8, flexDirection: "row", gap: 4 },
  way: { width: 44, height: 44, alignItems: "center", justifyContent: "center" },
});
