// The map of the SDK for the iPhone (../../../swift/Sources/AppdMap/MapView.swift), in a place that React Native gives it. What stands on it are its
// children, and it puts them where they belong by itself: nobody waits for JavaScript while it moves.
import { codegenNativeComponent, type CodegenTypes, type HostComponent, type ViewProps } from "react-native";

export interface NativeProps extends ViewProps {
  /** How far east, and how far north. */
  center?: ReadonlyArray<CodegenTypes.Double>;
  zoom?: CodegenTypes.WithDefault<CodegenTypes.Double, 13>;
  /** Where each of the children stands: two numbers for each. */
  places?: ReadonlyArray<CodegenTypes.Double>;
}
export default codegenNativeComponent<NativeProps>("AppdMap", { excludedPlatforms: ["android"] }) as HostComponent<NativeProps>;
