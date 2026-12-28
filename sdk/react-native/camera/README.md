# The camera, in React Native

A [piece](../../pieces.md) for an app in React Native that shows an [appd](https://appd.nimbusxr.us) application: what the camera at the back sees, in the place
that a component gives it, and what it reads there (QR codes and the usual bar codes).

```tsx
import { CameraScanner } from "@nimbusxr/appd-react-native-camera";

<AppdScreens at="https://library.example/library/main/desk" pieces={{ scanner: CameraScanner }} />
```

An iPhone asks for the camera with your sentence: `NSCameraUsageDescription` in `Info.plist`.
