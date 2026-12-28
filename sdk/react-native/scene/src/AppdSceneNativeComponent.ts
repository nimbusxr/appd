// The view of the SDKs for the iPhone (../../../swift/Sources/AppdScene/SceneView.swift) and Android (../../../android/scene/src/view), in a place that
// React Native gives it. What stands in it are its children, and it puts them where they belong by itself: nobody waits for JavaScript while it is turned.
import { codegenNativeCommands, codegenNativeComponent, type CodegenTypes, type HostComponent, type ViewProps } from "react-native";
import type * as React from "react";

export interface NativeProps extends ViewProps {
  /** What there is to see, as `starters/pieces/scene.schema.json` has it. */
  scene?: CodegenTypes.UnsafeMixed;
  /** The colours that are named in it, as numbers. */
  colors?: CodegenTypes.UnsafeMixed;
  /** What has this key has the colour that is said for it. */
  chosen?: string;
  /** For each of the children which of `things` it is. */
  stands?: ReadonlyArray<CodegenTypes.Int32>;
  onPressed?: CodegenTypes.DirectEventHandler<Readonly<{ key: string }>>;
  /** There is nothing here that could draw it. */
  onCannot?: CodegenTypes.DirectEventHandler<null>;
}
interface NativeCommands {
  /** Turned by so many degrees, and so many times nearer. */
  goes: (view: React.ComponentRef<HostComponent<NativeProps>>, turn: CodegenTypes.Double, tilt: CodegenTypes.Double, near: CodegenTypes.Double) => void;
}
export const Commands: NativeCommands = codegenNativeCommands<NativeCommands>({ supportedCommands: ["goes"] });
export default codegenNativeComponent<NativeProps>("AppdScene") as HostComponent<NativeProps>;
