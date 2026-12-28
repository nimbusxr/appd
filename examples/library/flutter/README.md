# The library, as a Flutter app

All of it is `lib/main.dart`. It has no word of a library: another screen, or another look, is a release of a component.

Flutter makes the projects for the phones, which are not kept here. Once, in this folder:

```sh
flutter create --platforms=ios,android --org dev.appd --project-name library_app .
/usr/libexec/PlistBuddy -c 'Add :NSFaceIDUsageDescription string "To lend you a book"' -c 'Add :NSCameraUsageDescription string "To read the number on a book"' ios/Runner/Info.plist
```

Then, with the library running (`../README.md`) and a simulator open:

```sh
flutter run --dart-define=AT=http://127.0.0.1:8787/library/main/desk
```

It carries the node that lets it go on with no connection, which is built before: `sh ../../../sdk/dart/node/build.sh ios`, or `android`.

What Flutter 3.50 made needs changes by hand:

- For an iPhone, iOS 17 in the place of 15, because appd builds for nothing older: `IPHONEOS_DEPLOYMENT_TARGET = 17.0` at the end of
  `ios/Flutter/Debug.xcconfig` and `Release.xcconfig`, and `platform :ios, '17.0'` in `ios/Podfile`.
- For the simulator only this Mac's own processor, because the node is built for no other: `EXCLUDED_ARCHS[sdk=iphonesimulator*] = x86_64`
  at the end of `ios/Flutter/Debug.xcconfig`.
- For Android, `minSdk = 30` in `android/app/build.gradle.kts`, because from there on a phone asks for its owner in one way.
