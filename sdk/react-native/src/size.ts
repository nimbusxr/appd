import { useLayoutEffect, type ComponentRef, type RefObject } from "react";
import type { LayoutChangeEvent, View } from "react-native";

export type Size = (width: number, height: number) => void;
type Ref = RefObject<ComponentRef<typeof View> | null>;

/** How large something is, without what moves it: asked of itself, since `measure` counts the scaling of all that is around it. */
const ask = ({ current }: Ref, heard: Size): void => current?.measureLayout(current, (_x, _y, width, height) => heard(width, height));

/**
 * Says how large something is, before anybody sees it, and whenever that is another. `onLayout` alone isn't enough: it comes when the first
 * picture was shown, and not at all where React Native had to do a change twice, since something else changed the screen at the same moment.
 */
export function useSize(ref: Ref, heard?: Size): ((e: LayoutChangeEvent) => void) | undefined {
  useLayoutEffect(() => { if (heard) ask(ref, heard); });
  return heard && (({ nativeEvent: { layout } }) => heard(layout.width, layout.height));
}
