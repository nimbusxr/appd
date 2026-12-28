import { AsTallAsWide, type Told } from "@nimbusxr/appd-react-native";
import { useEffect, type ReactNode } from "react";
import { Platform, StyleSheet, View } from "react-native";
import MapPlace from "./AppdMapNativeComponent.ts";

/**
 * A map with blocks on it, for the name `map` or any other: `pieces={{ map: AppleMap }}`. What it is told:
 *
 *     { "center": [lon, lat], "zoom": 13, "markers": [ { "at": [lon, lat], "key": "main", "block": { … } } ] }
 *
 * A marker is a block. It stands with the middle of its lower edge at its place, as a pin does, or with its own middle (`"anchor": "center"`), and what
 * happens when it is pressed is its own `press`. Where somebody moves the map to, it stays, until its component says another `center` or `zoom`. A finger
 * on it moves the map, and not the page. Only an iPhone has this map: anywhere else the block's `fallback` is there.
 */
export function AppleMap(told: Told): ReactNode {
  const { cannot } = told;
  useEffect(() => { if (Platform.OS !== "ios") cannot(); }, []);
  return Platform.OS === "ios" ? <Apple {...told} /> : null;
}
function Apple({ says, draw }: Told): ReactNode {
  const markers = (Array.isArray(says?.markers) ? says.markers : []).filter((one: any) => place(one?.at) && one.block), center = place(says?.center);
  return (
    <AsTallAsWide>
      <MapPlace style={StyleSheet.absoluteFill} center={center} zoom={typeof says?.zoom === "number" ? says.zoom : 13} places={markers.flatMap((one: any) => place(one.at)!)}>
        {markers.map((one: any, n: number) => <View key={one.key === undefined ? `#${n}` : String(one.key)} collapsable={false} pointerEvents="box-none" style={[at.foot, one.anchor === "center" && at.middle]}>{draw([one.block], true)}</View>)}
      </MapPlace>
    </AsTallAsWide>
  );
}
const place = (said: unknown): number[] | undefined => (Array.isArray(said) && Number.isFinite(said[0]) && Number.isFinite(said[1]) ? [said[0], said[1]] : undefined);
const at = StyleSheet.create({
  // (From the upper left corner the map moves them to where they stand: a block has the middle of its lower edge there, and may be as large as all of the map.)
  foot: { position: "absolute", left: "-50%", top: "-100%", width: "100%", height: "100%", alignItems: "center", justifyContent: "flex-end" },
  middle: { top: "-50%", justifyContent: "center" },
});
