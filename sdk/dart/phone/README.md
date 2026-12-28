# What an app asks of a phone

What an [appd](https://appd.nimbusxr.us) app in Flutter asks of an iPhone or an Android phone and Flutter has no word for: where secrets are kept, whether
whoever holds the phone is its owner, and where the app's own files go.

```dart
import 'package:appd/appd.dart';
import 'package:appd_phone/appd_phone.dart';

const at = 'https://library.example/library/main/desk';
final phone = await Phone.open();
final app = AppdApp(at, device: phone.device)..owner = Phone.owner;
```

An iPhone asks for its owner's face with your sentence: `NSFaceIDUsageDescription` in `Info.plist`.
