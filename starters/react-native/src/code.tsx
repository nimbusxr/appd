// A text as a code that a camera reads (a QR code): the piece `code`, of which a component says
//
//   { "piece": { "name": "code", "says": { "text": { "$value": "code" }, "below": <block> } }, "label": "For the other device to read" }
//
// `below` stands under it. While there is no text nothing is drawn. A text that is more than such a code can hold (4,296 letters of the kind that go
// close together, or 2,953 bytes) cannot be drawn: then it is the `fallback`. Another piece under the same name may send the text in its own way.
import { qr } from "@nimbusxr/appd-pieces/qr";
import type { Told } from "@nimbusxr/appd-react-native";
import { useEffect, useMemo, type ReactNode } from "react";
import { View } from "react-native";
import Svg, { Path } from "react-native-svg";

/** The white around it that a camera needs, in squares. */
const EDGE = 4;

export function Code({ says, cannot, draw }: Told): ReactNode {
  const text = String(says?.text ?? ""), rows = useMemo(() => (text ? qr(text, true) : []), [text]), n = rows.length + 2 * EDGE;
  useEffect(() => { if (text && !rows.length) cannot(); }, [text, rows]);
  // What is dark side by side is one piece of the drawing.
  const dark = useMemo(() => rows.map((row, y) => [...row.matchAll(/1+/g)].map((run) => `M${run.index + EDGE} ${y + EDGE}h${run[0].length}v1h-${run[0].length}z`).join("")).join(""), [rows]);
  if (!rows.length) return null;
  // Dark on white, whatever the colours around it are: half of the readers know no other.
  return (
    <View style={{ gap: 10 }}>
      <View style={{ width: "100%", aspectRatio: 1, borderRadius: 12, overflow: "hidden", backgroundColor: "#ffffff" }}><Svg width="100%" height="100%" viewBox={`0 0 ${n} ${n}`}><Path d={dark} fill="#000000" /></Svg></View>
      {says.below ? draw([says.below]) : null}
    </View>
  );
}
