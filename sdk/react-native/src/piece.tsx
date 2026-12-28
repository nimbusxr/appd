import type { ReactNode } from "react";
import { StyleSheet, View, type StyleProp, type ViewStyle } from "react-native";

/** As wide as there is room, and where nothing says how tall, as tall as wide: for a piece that has no size of its own. What is in it lies in layers
 *  (`StyleSheet.absoluteFill`). */
export function AsTallAsWide({ style, children }: { style?: StyleProp<ViewStyle>; children: ReactNode }): ReactNode {
  return <View pointerEvents="box-none" style={[at.room, style]}><View style={at.square} />{children}</View>;
}
const at = StyleSheet.create({ room: { flexGrow: 1, flexShrink: 1, overflow: "hidden" }, square: { width: "100%", aspectRatio: 1 } });
