import { AsTallAsWide, type Told } from "@nimbusxr/appd-react-native";
import type { ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import Camera from "./AppdCameraNativeComponent.ts";

/**
 * What the camera at the back sees, and what it reads there, for the name `scanner` or any other: `pieces={{ scanner: CameraScanner }}`. What it is told:
 *
 *     { "name": "code", "formats": ["ean_13", "qr_code"], "over": { … } }
 *
 * What it read stands under `name`, and then `found` happened: once for each code, and again for the same one after another was read or it was out of
 * sight for two seconds. Without `formats` it reads all it can. `over` is a block that lies over the picture. It is the same camera as in the SDKs for the
 * iPhone and for Android. The iPhone wants to be told in Info.plist what it is for (`NSCameraUsageDescription`).
 */
export function CameraScanner({ says, happened, cannot, draw }: Told): ReactNode {
  return (
    <AsTallAsWide style={at.dark}>
      <Camera style={StyleSheet.absoluteFill} pointerEvents="none" formats={says?.formats} onFound={({ nativeEvent }) => happened("found", { [says?.name]: nativeEvent.code })} onCannot={cannot} />
      {says?.over ? <View style={StyleSheet.absoluteFill} pointerEvents="box-none">{draw([says.over])}</View> : null}
    </AsTallAsWide>
  );
}
const at = StyleSheet.create({ dark: { backgroundColor: "#000000" } });
