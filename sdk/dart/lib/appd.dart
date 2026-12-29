/// The appd SDK for Dart: what an app needs to be the face of an application. It draws nothing and says nothing in words, and there is
/// nothing of Flutter in it.
///
///     final app = AppdApp('https://library.example/library/main/desk', device: await Files.open(folder)), screen = app.screen(app.home);
///     final stop = screen.listen(() => draw(screen.view));
///     app.onGo = (place) => open(place);
///
/// The application's components say which screens there are and what is on them. Where somebody is, and the way back, is the app's.
library;

export 'src/app.dart' show AppdApp, AppView, Link, Notice, Owned, Told, Way;
export 'src/device.dart' show Device, Files, Heard, Over, Safe;
export 'src/json.dart' show Json, kept, same;
export 'src/link.dart' show FromLink;
export 'src/node.dart' show Node, NodeLibrary;
export 'src/place.dart' show Place;
export 'src/press.dart' show Action, Change, Done, Kept, Outcome, Refused, Unreachable;
export 'src/screen.dart' show Panel, Screen, ScreenState, ScreenView;
export 'src/signed.dart' show Handed;
export 'src/visit.dart' show Visits;
