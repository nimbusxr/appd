// All there is of this app. What is on its screens the application's components say, while it runs: it names none of them. `linked` has it go on
// with no connection. `pieces` are what a component may place among its blocks: what the camera reads, things in three dimensions, and a map.
import { CameraScanner } from "@nimbusxr/appd-react-native-camera";
import { AppleMap } from "@nimbusxr/appd-react-native-map";
import { linked } from "@nimbusxr/appd-react-native-node";
import { SolidScene } from "@nimbusxr/appd-react-native-scene";
import { AppdScreens } from "@nimbusxr/appd-react-native-ui";
import { AppRegistry } from "react-native";

const pieces = { scanner: CameraScanner, scene: SolidScene, map: AppleMap };
AppRegistry.registerComponent("library", () => () => <AppdScreens at="http://127.0.0.1:8787/library/main/desk" node={linked} pieces={pieces} />);
