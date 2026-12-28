// The appd SDK for React Native. The application itself is the web SDK's, with a phone for a browser; here is what draws its screens.
//
//   const app = new App(phone("https://library.example/library/main/desk"));
//   <BlockScreen app={app} place={app.home} go={open} />
export { App, type Owned, type Panel, type Place, type ScreenView, type View, type Way } from "@nimbusxr/appd-web";
export { Blocks } from "./blocks.tsx";
export { development, owner, phone, remember, was, type Phone } from "./device.ts";
export { led, type Led } from "./link.ts";
export type { NodeLibrary } from "./node.ts";
export { AsTallAsWide } from "./piece.tsx";
export { BlockScreen, themed, useApp, useScreen, type BlockScreenProps } from "./screen.tsx";
export type { Around, Block, On, Told } from "./stage.ts";
export { Palette } from "./look.ts";
