import 'dart:async';
import 'dart:math';

import 'app.dart';
import 'json.dart';
import 'place.dart';
import 'screen.dart';

// A press that the device signs instead of sending it, for somebody to hand to another device; and what another device handed to this one.
//
//   { "method": "POST", "path": "/returns", "body": …, "sign": { "agrees": "Hand back Emma at the main library", "into": "code" } }
//
// Who signs, and who checks it, is the device's own node: this is what an app does with that. It asks first ([AppdApp.agree]), has the node sign,
// and puts the text on the screen under the name that the component said. How that text gets to the other device is the application's.

/// What this device knows of something that was handed to it.
final class Handed {
  const Handed([this.agrees, this.slip]);
  /// The sentence that somebody said yes to on their own device. No component is told it.
  final String? agrees;
  /// This device's own word on what it did for them, once it did it: a text to hand back.
  final String? slip;
  /// Is this something that one device handed another? It is for the device to read, and no component is sent it.
  static bool isOne(Object? it) => it is String && it.trimLeft().startsWith('APPD1:');
}

/// `came`: where the answer to it will stand. `over`: when its time is; what came from the other device has none.
class _One { _One(this.id, this.text, [this.came, this.over]); final String id, text; final String? came; final Timer? over; }

/// What stands on a screen because this device put it there, by its name: what it signed, and what the other one said to it. It can be drawn.
/// Nobody else changes it, and no request takes it along.
class Own {
  Own(this._changed);
  /// The names of which something is another.
  final void Function(Set<String> names) _changed;
  final _all = <String, _One>{};
  bool has(String name) => _all.containsKey(name);
  String? text(String name) => _all[name]?.text;
  /// What stands under names that begin with this, without it.
  Map<String, String> texts(String begins) => {for (final MapEntry(:key, :value) in _all.entries) if (key.startsWith(begins)) key.substring(begins.length): value.text};
  /// It was signed: the text stands there until its time is over. What stood where the answer will be is of an earlier one.
  void signed(Json made, String into, String? came) {
    _ends(into); if (came != null) _ends(came);
    final left = max(0, (made['expires'].whole ?? 0) - DateTime.now().millisecondsSinceEpoch);
    _all[into] = _One(made['id'].text, made['code'].text, came, Timer(Duration(milliseconds: left), () { if (_ends(into)) _changed({into}); }));
    _changed({into, ?came});
  }
  /// The other device said this to it. True: it was signed here.
  bool answered(String id, String says) {
    final name = _all.keys.where((name) => _all[name]!.id == id && _all[name]!.over != null).firstOrNull; if (name == null) return false;
    final came = _all[name]!.came; _ends(name);
    if (came != null) _all[came] = _One(id, says);
    _changed({name, ?came});
    return true;
  }
  void came(String name, String id, String says) { if (has(name)) return; _all[name] = _One(id, says); _changed({name}); }
  void forget() { for (final one in _all.values) { one.over?.cancel(); } _all.clear(); }
  bool _ends(String name) { final it = _all.remove(name); it?.over?.cancel(); return it != null; }
}

/// What was handed to this device, by the id of what was agreed to, for as long as the same person is here.
class Hands {
  Hands(this._app);
  final AppdApp _app;
  var _known = <String, Handed>{};
  /// Asked for the first time, that is nothing, and whoever draws it is told when it is more.
  Handed of(String id) => _known[id] ?? () { _known[id] = const Handed(); unawaited(asks(id)); return const Handed(); }();
  /// Something may have been done with it since.
  Future<void> asks(String id) async {
    // (Only a device that carries the application was handed anything.)
    if (!_app.carries) return;
    final known = _known; Answered r;
    try { r = await _app.ask('GET', '_shown/${Place.written(id)}', quiet: true); } catch (_) { return; }
    if (!r.ok || !identical(known, _known)) return;
    final had = known[id], now = Handed(r.body['agrees'].word, r.body['slip']['code'].word);
    if (had?.agrees == now.agrees && had?.slip == now.slip) return;
    known[id] = now; _app.speaks(id);
  }
  /// Somebody else is here.
  void forget() => _known = {};
}

/// What the person agrees to: one request, in the scope that the screen is of.
Json purpose(AppdApp app, Json action, Object? body) => Json({'scope': app.scope, 'method': action['method'].text, 'path': '/${action['path'].text.replaceFirst(RegExp('^/'), '')}', 'body': body});

/// Something that another device handed over: this device reads it, checks it, and opens the application's screen for it.
Future<void> reads(AppdApp app, String text) async {
  final who = app.view.who; Answered? r;
  try { r = await app.ask('POST', '_read', body: {'code': text.trimLeft()}); } catch (_) { /* nobody answered */ }
  if (who != app.view.who) return;
  if (r == null || !r.ok) return app.tell(Told.unread, r?.answer['error']['message'].word);
  final id = r.answer['shown']['id'].text, shown = app.view.shell['shown'].text;
  if (id.isNotEmpty) { if (shown.isEmpty) { app.tell(Told.unread); } else { app.onGo?.call(Place('$shown/$id')); } return; }
  // It answers something that was signed here: whoever holds this device sees that where they had pressed.
  final slip = r.answer['slip'];
  app.tell(Told.read);
  if (app.answered(slip['consent'].text, slip['says'].text) case Screen(isShown: false, :final place)) app.onGo?.call(place);
}
