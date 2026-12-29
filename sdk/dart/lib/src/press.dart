import 'dart:async';

import 'app.dart';
import 'device.dart';
import 'json.dart';
import 'place.dart';
import 'screen.dart';
import 'signed.dart';
import 'visit.dart';

/// What came of a press. [said] is in the application's own words, where it has some.
sealed class Outcome {
  const Outcome({this.said});
  final String? said;
  bool get isDone => this is Done;
  /// The reason for a refusal as one word, if the component gave one.
  String? get why => null;
  /// A reason in words for each input that a refusal is about, by the input's name.
  Map<String, String> get fields => const {};
  Change? get change => null;
}
/// It is done. [go]: where it leads. [change]: this device did it by itself, and the origin has yet to agree.
final class Done extends Outcome { const Done(this.answer, {super.said, this.go, this.change}); final Json answer; final Place? go; @override final Change? change; }
/// It is not done.
final class Refused extends Outcome { const Refused(this.status, {super.said, this.why, this.fields = const {}}); final int status; @override final String? why; @override final Map<String, String> fields; }
/// This device has it, and sends it when there is a connection. What becomes of it [change] says.
final class Kept extends Outcome { const Kept(this.change); @override final Change change; }
/// It was begun, and nobody knows how far it got: that is no refusal, and a second change beside it may do all of it twice.
bool isUnknown(Json answer) => answer['error']['code'].text == 'HALF_DONE';

/// Nobody answered, and nobody knows whether it is done; or appd says so itself, in `said`, where whatever did it died over it and a person has to
/// look. Pressed again, it is still that one change. (What only looks is this too when the
/// person has left the screen: nobody waits for it any more.)
final class Unreachable extends Outcome { const Unreachable({super.said}); }

/// Something this device has, and the origin has yet to decide on.
final class Change {
  Change(this.id, this._settles);
  final String id;
  final Future<Outcome> Function() _settles;
  /// Done or refused, once the origin has decided: in a moment, or after days. Unreachable, if this device does not know it any more. Nobody
  /// is asked before somebody wants to know.
  late final Future<Outcome> settled = _settles();
}

/// A button of a component's, as it is now: `panel.action(piece['lend'])`.
final class Action {
  Action._(this._press, this._said, this.sending, this.underway, this.outcome);
  final Future<Outcome> Function(Map<String, Object?>) _press;
  final Json _said;
  String get label => _said['label'].text;
  String get name => _said['name'].text;
  String get style => _said['style'].text;
  /// Each press counts, also one more while the last is still being sent, as with a key of a calculator.
  bool get each => _said['each'].isTrue;
  /// It takes long, and what is pressed after it does not wait for it.
  bool get aside => _said['aside'].isTrue;
  /// It only looks. What was typed for it is not used up by it.
  bool get looks => looksOnly(_said['method'].text);
  /// What it asks for, by name: which inputs are this button's.
  Set<String> get asks => _said['body'].asks;
  /// It was pressed, and nothing has come of it yet.
  final bool sending;
  /// From the press until the screen has caught up with it: what is being removed is hidden while this is true.
  final bool underway;
  /// What came of the last press, until it is pressed again or the person leaves the screen.
  final Outcome? outcome;
  /// Press it. What is handed over goes into the request, where the component asks for it by that name.
  Future<Outcome> press([Map<String, Object?> values = const {}]) => _press(values);
}

/// What only looks: nothing changes by it, so it waits for nothing and has no key. For every host the core says so
/// (framework/core/src/method.rs, ADR 130); an app has no core to ask.
bool looksOnly(String method) => method == 'GET' || method == 'HEAD' || method == 'QUERY';

/// The body of a request: each place in it (`{ "$value": "book" }`) filled with what was handed over by that name, or else with what was put
/// on the screen; and what was handed over besides, under its own name. What the component said stays.
Object? filled(Json body, Map<String, Object?> given, Object? Function(String name) put) {
  final asked = body.asks;
  Object? fill(Object? part) => switch (part) {
    {r'$value': String name} => given.containsKey(name) ? given[name] : put(name),
    Map it => {for (final MapEntry(:key, :value) in it.entries) key as String: fill(value)},
    List it => [for (final one in it) fill(one)],
    _ => part,
  };
  final all = fill(body.value), more = {for (final MapEntry(:key, :value) in given.entries) if (!asked.contains(key)) key: value};
  return more.isEmpty || (all != null && all is! Map) ? all : {...more, ...?(all as Map?)};
}
/// A GET has no body: what was handed over goes into its address, text as it is and anything else as JSON. (So does what a tool is given:
/// framework/core/src/tools.rs.)
String asking(String path, Object? values) {
  final all = [if (values is Map) for (final MapEntry(:key, :value) in values.entries) if (value != null) '${Uri.encodeQueryComponent('$key')}=${Uri.encodeQueryComponent(value is String ? value : sent(value))}'];
  return all.isEmpty ? path : '$path${path.contains('?') ? '&' : '?'}${all.join('&')}';
}
/// Why something was refused, for each input that is wrong. A refusal names a part of the request, "reader.email"; the input is the one that filled it.
Map<String, String> inputs(Json answer, Json body) {
  String input(String part) {
    final names = part.split('.'); var at = body;
    for (var i = 0; !at.isNull; i++) {
      final name = at[r'$value'].word;
      if (name != null) return [name, ...names.skip(i)].join('.');
      if (i == names.length) break;
      final step = int.tryParse(names[i]), list = at.list;
      at = list.isNotEmpty ? (step != null && step < list.length ? list[step] : const Json(null)) : at[names[i]];
    }
    return part;
  }
  return {for (final (part, reason) in answer['error']['fields'].entries) input(part): reason.text};
}

/// One press. `who` pressed it. `body`: as it is sent. `gives`: how it is given up, where it only looks.
class _One {
  _One(this.of, this.who, this.panel, this.action, this.body, this.written);
  final _Known of; final int who; final Panel? panel; final Json action; Object? body; String written;
  late final Future<Outcome> outcome;
  Over? gives;
  /// Says after a while that it takes a moment longer.
  Timer? slow;
  /// The request it went out in; how it is sent, with the key that it keeps; and whether it goes in a request of its own.
  _Goes? goes; Sends? send; bool alone = false;
  _Visiting? visit;
}
/// Of one that leads to an address outside. `open`: its body, in which the place for what they come back with is left open. `went`: they were there.
/// `late`: it was kept, and is answered when nobody waits for it any more.
class _Visiting { _Visiting(this.it, this.open); final Visit it; final Object? open; bool went = false, late = false; }
/// So long somebody may be away where the app was ended meanwhile. After that, what they had pressed is over.
const _away = Duration(hours: 1);
/// One request, with several of them or one. `by`: when it was sent. `answers`: one for each that was done, and null where nobody answered.
class _Goes { _Goes(this.all, this.by); final List<_One> all; final int by; late final Future<List<Answered?>> answers; }
/// What is known of one button. `last`: its last press. `kept`: how many of its presses this device has, and the origin has not decided on.
/// `owed`: when something of it was done that the screen does not show yet.
class _Known {
  _Known(this.key, this.on);
  final String key; Screen on; _One? last; int kept = 0; List<int> owed = []; Outcome? outcome;
  bool sending = false, underway = false;
}
/// What waits for its turn, and what has it, in the order it was pressed.
class _Line { Future<void> last = Future.value(); final waits = <_One>[]; }
/// So much goes in one request: this many presses, and this many characters (four times that is what appd takes in, and text may grow on its way).
const _most = 32, _much = 1000000;

/// Everything that is pressed in this application. One after the other: what was pressed second happens second. The first goes out at once, and
/// what is pressed before its answer goes out together, in the next request. What a component says is done `aside` waits for its turn too, and
/// nobody waits for it.
class Presses {
  Presses(this._app);
  final AppdApp _app;
  final _known = <String, _Known>{};
  /// What was pressed and has no outcome yet, in the order it was pressed.
  final _going = <_One>[];
  /// What waits for its turn: another line for everybody who signs in or out.
  var _line = _Line();
  /// Something was answered since the screens were asked for, and the screen that came with the last of the answers.
  bool _late = false;
  Screen? _fresh;
  /// What waits behind something that nobody answered is not sent any more, nor what waits when somebody signs in or out.
  int _era = 0;

  String _key(Screen on, Panel panel, Json said) => '${on.place.address} ${panel.key} ${said['method'].text} ${said['path'].text} ${sent(said['body'].value)}';
  Action action(Screen on, Panel panel, Json said, int who) {
    final known = _known[_key(on, panel, said)];
    // (Whoever left a screen and came back finds what they pressed there.)
    if (known != null) known.on = on;
    if (!said['sign']['came'].isNull) on.mayCome(_key(on, panel, said), panel, said);
    return Action._((given) => _press(on, panel, said, given, who), said, known?.sending ?? false, known?.underway ?? false, known?.outcome);
  }

  /// `who`: whom it was drawn for. Somebody else who is here by now has pressed nothing.
  Future<Outcome> _press(Screen on, Panel panel, Json action, Map<String, Object?> given, int who) async {
    if (who != _app.view.who || action['method'].text.isEmpty) return const Unreachable();
    // What another device handed over is for this one to read, and not for a component.
    for (final name in {...action['body'].asks, ...given.keys}) { final it = given[name] ?? on.takes(panel, name); if (Handed.isOne(it)) { await _app.read(it as String); return const Done(Json(null)); } }
    final signs = !action['sign'].isNull, visit = signs || looksOnly(action['method'].text) ? null : Visit.of(action['visit']);
    // (Nothing is sent for what cannot be done here to its end.)
    if (visit != null && _app.visits == null) { _app.tell(Told.unasked); return const Refused(0, why: 'visit'); }
    // (Whoever says no has pressed nothing: the button is as it was.)
    if (!signs && !action['owner'].isNull && !await _app.owns(action['owner'].text)) return const Refused(0, why: 'owner');
    // (What somebody came back with only the device says.)
    final more = {for (final MapEntry(:key, :value) in given.entries) if (key != visit?.came) key: value}, open = filled(action['body'], more, (name) => name == visit?.came ? {r'$value': name} : on.takes(panel, name));
    final key = _key(on, panel, action), body = visit == null ? open : _brought(open, visit, {'at': _app.visits?.back}), written = sent(body);
    final known = _known[key] ??= _Known(key, on), path = action['path'].text, before = _going.where((one) => one.action['path'].text == path).lastOrNull;
    // Pressed again before anything came of it, it is the same change: unless each press counts, or something else was pressed there since.
    // (Small, large, and small again: that ends with small.)
    if (!action['each'].isTrue && before != null && before.of == known && (visit == null ? before.written == written : sent(before.visit?.open) == sent(open))) return before.outcome;
    final one = _One(known, who, panel, action, body, written)..visit = visit == null ? null : _Visiting(visit, open);
    // (What is signed is done here, once the person has agreed.)
    if (!signs) _slows(one);
    _going.add(one); known..last = one..outcome = null;
    one.outcome = signs ? _signs(one) : looksOnly(action['method'].text) ? _looks(one) : visit != null && !visit.asksFirst ? _leaves(one) : _waits(one);
    _shows(known);
    return one.outcome;
  }
  /// A body with what somebody came back with in its place, or beside what is there. What else was left open stays so.
  static Object? _brought(Object? open, Visit visit, Object? came) => filled(Json(open), {visit.came: came}, (name) => {r'$value': name});
  /// Whoever pressed it goes to an address outside first. It is sent when they are back.
  Future<Outcome> _leaves(_One one) async {
    final (came, outcome) = await _visits(one, one.visit!.it.leads(_app.visits!.back)!);
    if (came == null) { _over(one); return _hears(one, outcome); }
    _brings(one, came); return _waits(one);
  }
  /// Out there and back: what they came back with, or why they did not go or did nothing there.
  Future<(Object?, Outcome)> _visits(_One one, String to) async {
    const no = Refused(0, why: 'visit'); final visits = _app.visits;
    _rests(one);
    if (visits == null || to == Visit.no) { _app.tell(Told.refused); return (null, no); }
    // (From where there is no connection nobody is sent into nothing, away from what they have here.)
    if (_app.view.link.down) { _app.tell(Told.unreachable); return (null, const Unreachable()); }
    _app.note = sent({'place': one.of.on.place.address, 'key': one.of.key, 'action': one.action.value, 'open': one.visit!.open, 'whose': _whose, 'at': DateTime.now().millisecondsSinceEpoch});
    String? at; try { at = await visits.open(Uri.parse(to)); } catch (_) { /* it could not be opened */ }
    _app.note = '';
    if (one.who != _app.view.who) return (null, const Unreachable());
    return (at == null ? null : Visit.brought(at, visits.back), no);
  }
  void _brings(_One one, Object? came) { final visit = one.visit!..went = true; one..goes = null..send = null..body = _brought(visit.open, visit.it, came); one.written = sent(one.body); _slows(one); }
  /// The end of what they are known by here, which tells two apart and opens nothing.
  String get _whose { final all = _app.session; return all.length > 8 ? all.substring(all.length - 8) : all; }
  /// The answer said where to. When they are back it is sent once more, with what they came back with.
  Future<Outcome> _goesThere(_One one, String to) async {
    // (Days later nobody is sent anywhere. Pressed again it begins anew.)
    if (one.visit!.late) return _hears(one, const Unreachable());
    _going.add(one); _shows(one.of);
    final (came, outcome) = await _visits(one, to);
    if (came == null) { _over(one); return _hears(one, outcome); }
    _brings(one, came);
    final by = _app.stamp(), r = await _send(one);
    _over(one);
    return r?.status == 202 && r!.answer['pending'].isTrue ? _keeps(one, r, by) : _came(one, r, by);
  }
  /// Somebody is back whose app was ended meanwhile: what they had pressed is sent now, on the screen where they had pressed it. (Nothing comes of it for
  /// somebody else, nor for an address that nobody was led to from here.)
  Future<void> returns(Visits visits) async {
    final note = Json.of(_app.note);
    if (note.isNull || _going.any((one) => one.visit != null)) return;
    _app.note = '';
    final at = await visits.came?.call(), came = at == null ? null : Visit.brought(at, visits.back), visit = Visit.of(note['action']['visit']);
    if (came == null || visit == null || note['whose'].text != _whose || DateTime.now().millisecondsSinceEpoch - (note['at'].number ?? 0) > _away.inMilliseconds) return;
    final on = _app.screen(Place(note['place'].text)), known = _known[note['key'].text] ??= _Known(note['key'].text, on);
    if (!on.isShown) _app.onGo?.call(on.place);
    final one = _One(known, _app.view.who, null, note['action'], null, '')..visit = _Visiting(visit, note['open'].value);
    _brings(one, came);
    _going.add(one); known..last = one..outcome = null;
    one.outcome = _waits(one); _shows(known);
  }
  /// After so long without an answer whoever waits is told that it takes a moment longer: from when they pressed, or are back from outside. (Nobody waits
  /// for what is done aside.)
  static const _slow = Duration(seconds: 3);
  void _slows(_One one) { if (one.action['aside'].isTrue) return; final since = DateTime.now(); one.slow = Timer(_slow, () => _app.slows(one, since, one.who)); }
  /// Nobody waits for it now.
  void _rests(_One one) { one.slow?.cancel(); _app.over(one); }
  void _over(_One one) { _rests(one); _going.remove(one); }
  /// It changes nothing, so it waits for nobody, nobody waits for it, and no screen is another for it.
  Future<Outcome> _looks(_One one) async {
    final over = one.gives = Over(), method = one.action['method'].text, path = one.action['path'].text, by = _app.stamp();
    Answered? r;
    try { r = await (method == 'GET' ? _app.ask(method, asking(path, one.body), on: one.of.on, quiet: true, over: over) : _app.ask(method, path, body: one.body ?? const {}, on: one.of.on, quiet: true, over: over)); } catch (_) { /* nobody answered */ }
    _over(one);
    return _came(one, r, by);
  }
  /// The person is asked, and with their yes this device signs what the button says, in their name. Nothing is sent, so nothing waits for it, and
  /// no screen is another for it but where the text will stand.
  Future<Outcome> _signs(_One one) async {
    final over = one.gives = Over(), action = one.action, sign = action['sign'], into = sign['into'].text;
    Outcome ends(Outcome outcome) { _over(one); return _hears(one, over.isOver ? const Unreachable() : outcome); }
    if (!await _app.agrees(sign['agrees'].text)) return ends(const Refused(0, why: 'agrees'));
    if (!over.isOver && !action['owner'].isNull && !await _app.owns(action['owner'].text)) return ends(const Refused(0, why: 'owner'));
    if (over.isOver) return ends(const Unreachable());
    Answered? r;
    try {
      r = await _app.ask('POST', '_present', over: over, body: {'for': purpose(_app, action, one.body).value, 'agrees': sign['agrees'].value, if (!sign['holds'].isNull) 'holds': sign['holds'].value, if (!sign['records'].isNull) 'records': sign['records'].value});
    } catch (_) { /* nobody answered */ }
    if (over.isOver) return ends(const Unreachable());
    final made = r?.answer ?? const Json(null), said = made['error']['message'].word;
    if (r == null || r.away) { _app.tell(Told.unreachable, said); return ends(Unreachable(said: said)); }
    // Why this device cannot, is said where the text would stand.
    if (!r.ok) { _app.tell(Told.refused, said); return ends(Refused(r.status, said: said, why: made['error']['why'].word, fields: {into: said ?? ''})); }
    one.of.on.signed(one.panel!, made, into, sign['came'].word);
    final answer = Json({for (final name in const ['id', 'made', 'expires']) name: made[name].value}), done = action['done'].isNull ? null : told(action['done'].text, made), go = action['go'].isNull ? null : _app.to(action['go'].place ?? _app.home, made);
    if (done != null) { _app.tell(Told.done, done); } else { _app.hush({Told.refused, Told.unreachable}); }
    if (go != null && one.of.on.isShown) scheduleMicrotask(() => _app.onGo?.call(go));
    return ends(Done(answer, said: done, go: go));
  }
  /// It waits for its turn.
  Future<Outcome> _waits(_One one) {
    final line = _line, era = _era, begun = Completer<void>();
    final outcome = line.last.then((_) { begun.complete(); return _turn(one, line, era); });
    line.last = one.action['aside'].isTrue ? begun.future : outcome.then((_) {}, onError: (_) {});
    line.waits.add(one);
    return outcome;
  }
  /// Its turn has come.
  Future<Outcome> _turn(_One one, _Line line, int era) async {
    final aside = one.action['aside'].isTrue; var has = false, by = 0; int? at; Answered? r;
    if (aside) { if (era == _era) one.goes = _goes([one]); line.waits.remove(one); _settles(); }
    // (It may have gone out with what was pressed before it, and have its answer.)
    while (!has && era == _era) {
      final goes = one.goes ??= _goes(_joined(one, line)), had = await goes.answers, i = goes.all.indexOf(one);
      has = i < had.length; if (has) r = had[i];
      by = goes.by;
      // The screen that came with the last of them shows this one too.
      if (!(had.lastOrNull?.then ?? const Json(null)).isNull) at = by;
    }
    _over(one); _late = true; _fresh = null;
    final outcome = !has ? _hears(one, const Unreachable()) : r?.status == 202 && r!.answer['pending'].isTrue ? _keeps(one, r, by) : await _came(one, r, by, at);
    if (!aside) line.waits.remove(one);
    _settles(outcome is Unreachable);
    return outcome;
  }
  /// This one, whose turn it is, and what goes with it of what was pressed after it: up to something that goes by itself, or was pressed on another screen.
  List<_One> _joined(_One one, _Line line) {
    bool may(_One it) => !it.alone && !it.action['aside'].isTrue && it.visit == null && !it.action.has('session') && it.of.on == one.of.on;
    if (!_app.joins || !may(one)) return [one];
    var much = 0;
    return [...line.waits.take(_most).takeWhile((it) { much += it.written.length + it.action['path'].text.length; return it == one || (may(it) && much <= _much); })];
  }
  /// Send these.
  _Goes _goes(List<_One> all) {
    final one = all.first, last = all.last, goes = _Goes(all, _app.stamp());
    final sends = [for (final it in all) it.send ??= Sends(it.action['method'].text, it.action['path'].text, it.body == null ? null : it.written, lasts: !it.action['each'].isTrue)];
    // (The screen comes with the last there is, and where that leads somewhere else, nobody looks at it.)
    final Future<List<Answered?>> asked = all.length == 1 ? _send(one, key: sends.single.key).then((r) => [r])
      : _app.together(sends, on: last.of.on, then: last.action['go'].isNull && _line.waits.length <= all.length).then<List<Answered?>>((had) => had, onError: (_) => <Answered?>[null]);
    goes.answers = asked.then((had) { for (final it in all.skip(had.length)) { it.goes = null; it.alone = had.isEmpty; } return had; });
    for (final it in all) { it.goes = goes; }
    return goes;
  }
  /// What was done may show on every screen there is. While more is to come, they are not asked for.
  void _settles([bool quiet = false]) {
    if (_line.waits.isNotEmpty || !_late) return;
    final fresh = _fresh, all = fresh != null && !_known.values.any((one) => one.on == fresh && one.owed.isNotEmpty);
    _late = false; _app.stale(all ? fresh : null, quiet: quiet);
  }
  /// Send it, and ask for the screen as it is afterwards in the same answer: not while others wait, the last of them does; nor for what is done
  /// aside, whose screen may be older than one that others brought; and not where it leads somewhere else. Where the answer says who somebody is from
  /// now on, the screen is theirs.
  Future<Answered?> _send(_One one, {String? key}) async {
    final action = one.action, secret = action.has('session') && !action['session'].isNull;
    final then = (one.visit?.went ?? true) && action['go'].isNull && !action['aside'].isTrue && _line.waits.length <= 1;
    try {
      return await _app.ask(action['method'].text, action['path'].text, body: secret ? {...?(one.body as Map?), 'session': _app.session} : one.body, on: one.of.on, key: key,
        then: then && !secret, as: then && secret ? action['session'].text : null, lasts: !secret && !action['each'].isTrue, quiet: true);
    } catch (_) { return null; }
  }

  /// This device keeps it until the origin can be reached.
  Outcome _keeps(_One one, Answered r, int by) {
    final line = _line, of = one.of;
    Future<Outcome> decided() async {
      for (var wait = 1000.0; ; wait = (wait * 1.2).clamp(0, 5000)) {
        await Future<void>.delayed(Duration(milliseconds: wait.round()));
        if (line != _line) return const Unreachable();
        // Asked for again under its key, it is still that change, and the answer is what has become of it.
        final by = _app.stamp(), now = await _send(one, key: r.key);
        if (now == null || now.away || now.status == 202) continue;
        of.kept--; _late = true; _fresh = null;
        final outcome = await _came(one, now, by);
        _settles();
        return outcome;
      }
    }
    of.kept++; one.visit?.late = true;
    _app.tell(Told.kept);
    _takes(of, r, by);
    final settled = decided();
    return _hears(one, Kept(Change(r.answer['id'].text, () => settled)));
  }

  /// An answer, as whoever pressed hears it; and with it the screen as it is now. `by`: when it was sent. `shown`: a screen that was asked for
  /// then shows what came of it.
  Future<Outcome> _came(_One one, Answered? r, int by, [int? shown]) async {
    final of = one.of, action = one.action, at = shown ?? _app.stamp(), only = looksOnly(action['method'].text);
    // Somebody else is here by now, and it is nothing of theirs.
    if (one.who != _app.view.who) return _hears(one, const Unreachable());
    if (r == null || r.away) {
      final said = r?.answer['error']['message'].word;
      // (Nobody waited for what is done aside, or only looks.)
      if (!action['aside'].isTrue && !only) _era++;
      if (!(one.gives?.isOver ?? false)) _app.tell(Told.unreachable, said);
      return _hears(one, Unreachable(said: said));
    }
    final answer = r.answer, pending = r.pending, error = answer['error'], visit = one.visit, way = r.ok && visit != null && !visit.went ? visit.it.leads(_app.visits?.back ?? '', answer) : null;
    if (way != null) return _goesThere(one, way);
    final outcome = r.ok
      ? Done(answer, said: action['done'].isNull ? null : told(action['done'].text, answer), go: action['go'].isNull ? null : _app.to(action['go'].place ?? _app.home, answer), change: pending == null ? null : _app.agreed(pending, action['body']))
      : isUnknown(answer) ? Unreachable(said: error['message'].word)
      : Refused(r.status, said: error['message'].word, why: error['why'].word, fields: inputs(answer, action['body']));
    // (Nothing is known of the buttons for whoever comes now, but of the one that let them in.)
    var whose = r.session;
    if (r.ok && !action['session'].isNull) {
      final name = action['session'].text; whose = name.isEmpty ? '' : answer[name].text;
      await _app.signed(whose, r.then.isNull ? null : of.on); _known[of.key] = of;
    }
    // What went well without a word of its own is no longer refused, or out of reach.
    if (!r.ok || outcome.said != null) { _app.tell(r.ok ? Told.done : outcome is Unreachable ? Told.unreachable : Told.refused, outcome.said); } else if (!only) { _app.hush({Told.refused, Told.unreachable}); }
    if (of.last == one) of.outcome = outcome;
    _look(of);
    // (The screen that comes with it shows it, and whatever had been answered before it was sent.)
    if (!_takes(of, r, by, whose) && r.ok && !only) of.owed.add(at);
    if (outcome case Done(:final go?) when of.on.isShown) scheduleMicrotask(() => _app.onGo?.call(go));
    return _hears(one, outcome);
  }
  /// `whose` screen it is, where it is not whoever asked.
  bool _takes(_Known of, Answered r, int by, [String? whose]) { final took = !r.then.isNull && of.on.take(r.then, whose ?? r.session, by, alone: r.alone); if (took) _fresh = of.on; return took; }

  /// This screen shows all that had been answered by then.
  void caughtUp(Screen on, int by) { for (final one in _known.values) { if (one.on == on && one.owed.isNotEmpty) { one.owed = one.owed.where((at) => at > by).toList(); _look(one); } } }
  /// Nobody is at this screen any more. What came of what was pressed there was for whoever was.
  void left(Screen on) { _giveUp((of) => of.on == on); for (final one in [..._known.values]) { if (one.on == on) _drop(one); } }
  /// Somebody else is here now. What waits was pressed by whoever was here before, and is not sent in another's name.
  void forget() { _era++; _line = _Line(); _giveUp((_) => true); _known.clear(); }
  /// Whoever only wanted to look does not any more.
  void _giveUp(bool Function(_Known) which) { for (final one in [..._going]) { if (one.gives != null && which(one.of)) { one.of.last = null; one.gives!.end(); } } }

  bool _busy(_Known known) => _going.any((one) => one.of == known);
  void _drop(_Known known) { if (!_busy(known) && known.kept == 0 && _known[known.key] == known) _known.remove(known.key); }
  void _look(_Known known) { known.sending = _busy(known); known.underway = known.sending || known.kept > 0 || known.owed.isNotEmpty; }
  void _shows(_Known known) { _look(known); known.on.draw(); if (!known.on.isShown) _drop(known); }
  /// What came of a press, for whoever made it. The button shows it if it was the last: one made before that may be answered later.
  Outcome _hears(_One one, Outcome outcome) { if (one.of.last == one) one.of.outcome = outcome; _shows(one.of); return outcome; }
}
