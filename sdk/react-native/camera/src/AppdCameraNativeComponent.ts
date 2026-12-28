// The camera of the SDKs for the iPhone (../../../swift/Sources/AppdCamera/CameraView.swift) and Android (../../../android/camera/src/view), in a place that
// React Native gives it. It asks whether it may, and is on for as long as it is on the screen.
import { codegenNativeComponent, type CodegenTypes, type HostComponent, type ViewProps } from "react-native";

export interface NativeProps extends ViewProps {
  formats?: ReadonlyArray<string>;
  onFound?: CodegenTypes.DirectEventHandler<Readonly<{ code: string }>>;
  /** There is no camera, or nobody may use it. */
  onCannot?: CodegenTypes.DirectEventHandler<null>;
}
export default codegenNativeComponent<NativeProps>("AppdCamera") as HostComponent<NativeProps>;
