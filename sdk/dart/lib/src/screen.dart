import 'dart:async';
import 'dart:math';

import 'app.dart';
import 'device.dart';
import 'json.dart';
import 'place.dart';
import 'press.dart';
import 'signed.dart';

/// A part of a screen, some component's: [from] says which, and [team] whose, if that was given a name. Another object as soon as something
/// in it changes, one of its buttons too, and the same one otherwise.
final class Panel {
  Panel._(this._on, this._said, this.pieces, this.away, this._who) : signed = _on._own.texts('${_said['id'].text}/');
  final Screen _on; final Json _said; final int _who;
  /// What is on it, top to bottom: an object with one key that says what it is. Whoever meets one that they do not know leaves it out.
  final List<Json> pieces;
  /// There is no connection: what is asked here reaches nobody but this device.
  final bool away;
  String get id => _said['id'].text;
  String get from => _said['from'].text;
  String get key => '$from#$id';
  String get team => _said['team'].text;
  String get slot => _said['slot'].text;
  String get title => _said['title'].text;
  String get version => _said['version'].text;
  /// The component could not say what is on it, just now. It is asked again.
  bool get failed => _said['failed'].isTrue;
  /// It goes to the edge of the screen, whatever room the others have around them ([ScreenView.padding]).
  bool get edge => _said['edge'].isTrue;
  /// What this device put on it under these names: what it signed (`"sign"` of a button says where), and what the other device said to it. It is
  /// gone when its time is over.
  final Map<String, String> signed;

  /// A button in it, as it is now.
  Action action(Json said) => _on.app.presses.action(_on, this, said, _who);
  /// Something the person chose or typed here, for a button that asks for it: one of this panel (`{ "$value": "colour" }`), or of another on
  /// the screen (`{ "$value": "ink/colour" }`). Null: they did not. The panel is not another one for it.
  void put(String name, Object? value) { if (_who == _on.app.view.who) _on.puts(this, name, value); }
  /// What stands on the screen under a name of this panel, or of another (`ink/colour`): what this device put there itself, or whatever was put
  /// there last.
  Object? given(String name) => _on.given(this, name);
  /// Hear of whatever is put on this screen, by its name with the panel's before it, until what this returns is called: and first of what other
  /// panels have put under a name of this one. (Not of what this device put on it itself, which is [signed].)
  void Function() heeds(void Function(String name) changed) => _on.heeds(this, changed);
  /// What this device knows of something that was handed to it, by the id of what was agreed to. It may be nothing yet: the panel is another one
  /// when it is more.
  Handed handed(String id) => _on.handed(this, id);
  /// Something was read, with a camera or in any other way. True: another device handed it over, and this one reads it. It is for no component.
  bool takes(Object? it) { if (!Handed.isOne(it)) return false; unawaited(_on.app.read(it as String)); return true; }
  /// Ask for more of a list in it that says there is more (`{ "scroll": { "children": […], "more": { … } } }`). What comes stands behind
  /// what is there, in another panel, as with any change. With no connection nothing comes: ask again.
  Future<void> more() => _on.more(key);
  /// Which of that list are in sight, by their `key`: only these are asked for again when something changed.
  void sees(Iterable<String> keys) => _on.sees(key, keys);
}

/// [opening]: nobody has said yet. [missing]: no screen is at this place. [away]: some of it, or all, needs a connection, and this device has
/// none; `panels` is what there is.
enum ScreenState { opening, here, missing, away }

/// A screen, as it is now.
final class ScreenView {
  const ScreenView({this.state = ScreenState.opening, this.title = '', this.gap, this.padding, this.panels = const []});
  final ScreenState state;
  final String title;
  /// How much room its owner wants between its panels, and around all of them. Null: whoever draws decides.
  final double? gap, padding;
  final List<Panel> panels;
}

/// A list that says there is more, with what was asked for besides.
class _List {
  _List(this.said, this.first, this.more);
  List<Json> said; List<Object?> first; Object? more; final parts = <_Part>[]; var seen = <String>{}; bool wanted = false;
  /// All of it, each once: the first that says so is right.
  List<Object?> get rows { final had = <Object?>{}; return [for (final one in [first, ...parts.map((part) => part.blocks)].expand((it) => it)) if (_keyed(one) == null || had.add(_keyed(one))) one]; }
}
/// `ask`: what it was asked for with. `stale`: something changed since.
class _Part { _Part(this.ask, this.blocks); Object? ask; List<Object?> blocks; bool stale = false; }
Object? _keyed(Object? it) => it is Map ? it['key'] : null;
/// The list among these that goes on.
Map? _longer(Object? it) {
  if (it is Map) { final scroll = it['scroll']; if (scroll is Map && scroll['more'] != null) return it; }
  for (final inside in it is Map ? it.values : it is List ? it : const []) { final found = _longer(inside); if (found != null) return found; }
  return null;
}
Object? _instead(Object? it, Map one, Map other) => identical(it, one) ? other : it is List ? [for (final inside in it) _instead(inside, one, other)] : it is Map && identical(_longer(it), one) ? {for (final MapEntry(:key, :value) in it.entries) key as String: _instead(value, one, other)} : it;
List<Json> _drawn(_List list) {
  final all = [for (final one in list.said) one.value], it = _longer(all)!, scroll = it['scroll'] as Map;
  return Json(_instead(all, it, {...it, 'scroll': {...scroll, 'children': list.rows, 'more': list.more}})).list;
}
/// What stood at the end of a part and is not in it any more: the next one has it, until that is asked for again.
List<Object?> _left(List<Object?> was, List<Object?> now) { final there = now.map(_keyed).toSet(); return was.sublist(was.lastIndexWhere((one) => there.contains(_keyed(one))) + 1); }
void _follows(_Part part, List<Object?> first, Object? ask) { part.blocks = [...first, ...part.blocks]; if (!same(part.ask, ask)) { part.ask = ask; part.stale = true; } }

/// One screen: what is at a place, as it is now, for as long as somebody shows it.
final class Screen {
  Screen(this.app, this.place);
  final AppdApp app;
  final Place place;
  /// What there is to draw, now. A new object each time something in it changed.
  ScreenView get view => _awake || _whose == app.session ? _now : const ScreenView();
  var _now = const ScreenView();
  /// Who was shown what is in it. Whoever comes after them is not.
  String _whose = '';
  final _listeners = <void Function()>{};
  var _had = <String, Panel>{};

  /// Show it: it hears of whatever changes, until what this returns is called. Shown again after that, it has what it had, and is asked for.
  void Function() listen(void Function() changed) {
    _listeners.add(changed); opens();
    if (_listeners.length == 1) _lives();
    return () { _listeners.remove(changed); Timer.run(() { if (!isShown) _leaves(); }); };
  }
  void _say(ScreenView next) { _now = next; for (final changed in [..._listeners]) { changed(); } }
  bool get isShown => _listeners.isNotEmpty;
  bool _awake = false;
  /// Somebody shows it, or is about to: it is asked for. (If nobody does in all that time, it was in vain.)
  void opens() {
    if (_awake) return;
    _awake = true; app.opens(this);
    if (_whose != app.session) { _had = {}; _now = const ScreenView(); }
    unawaited(load());
    Timer(const Duration(seconds: 10), () { if (!isShown) _leaves(); });
  }
  void _leaves() {
    if (!_awake) return;
    _awake = false;
    _stops(); _again = false;
    _pending?.cancel(); _retrying?.cancel(); _renew(const []);
    app.left(this); draw();
  }
  /// Asks once more, for whoever pulls the page down.
  Future<void> refresh() => load();

  // ---- what was put on it ---------------------------------------------------------------------
  final _values = <String, Object?>{};
  /// Of these, what one panel put under a name of another, by that name: it is the other's to begin with, whenever that one is drawn.
  final _others = <String>{};
  final _heeding = <void Function(String)>[];
  String named(Panel panel, String name) => name.contains('/') ? name : '${panel.id}/$name';
  Object? given(Panel panel, String name) { final at = named(panel, name); return _own.text(at) ?? _values[at]; }
  void Function() heeds(Panel panel, void Function(String name) changed) {
    final begins = '${panel.id}/';
    void one(String at) { if (!at.startsWith(begins) || !_own.has(at)) changed(at); }
    _heeding.add(one); [..._others].where((at) => at.startsWith(begins)).forEach(one);
    return () => _heeding.remove(one);
  }
  void _heard(String at) { for (final one in [..._heeding]) { one(at); } }
  /// What a request may take along of it: nothing that this device put there itself.
  Object? takes(Panel panel, String name) { final at = named(panel, name); return _own.has(at) ? null : _values[at]; }
  void puts(Panel panel, String name, Object? value) {
    final at = named(panel, name);
    if (value == null) { _values.remove(at); } else { _values[at] = value; }
    if (at.startsWith('${panel.id}/')) { _others.remove(at); } else { _others.add(at); }
    _heard(at);
  }

  // ---- what this device signed, and was handed ------------------------------------------------
  late final _own = Own((names) { _touched((panel) => names.any((name) => name.startsWith('${panel.id}/'))); names.forEach(_heard); });
  void _touched(bool Function(Panel) which) => _shows({for (final MapEntry(:key, value: was) in _had.entries) if (which(was)) key: _alive(was, was._said, was.pieces, pressed: true)});
  void signed(Panel panel, Json made, String into, String? came) => _own.signed(made, named(panel, into), came == null ? null : named(panel, came));
  bool answered(String id, String says) => _own.answered(id, says);
  /// What was handed to this device and is spoken of here, by its id, and on which panels.
  final _speaks = <String, Set<String>>{};
  Handed handed(Panel panel, String id) { (_speaks[id] ??= {}).add(panel.key); return app.hands.of(id); }
  void speaks(String id) { final keys = _speaks[id]; if (keys != null) _touched((panel) => keys.contains(panel.key)); }
  /// The buttons here for which another device may have answered something, also before the app was opened again.
  final _mayCome = <String, (Panel, Json)>{};
  void mayCome(String key, Panel panel, Json said) { if (!_mayCome.containsKey(key)) scheduleMicrotask(_answers); _mayCome[key] = (panel, said); }
  bool _hearing = false;
  Future<void> _answers() async {
    _mayCome.removeWhere((_, one) => !_had.containsKey(one.$1.key));
    if (!app.carries || _mayCome.isEmpty || _hearing) return;
    _hearing = true;
    final who = app.view.who; Answered? r;
    try { r = await app.ask('GET', '_present', quiet: true); } catch (_) { /* it is asked with the next read */ }
    _hearing = false;
    if (r == null || !r.ok || who != app.view.who) return;
    for (final (panel, said) in [..._mayCome.values]) {
      final asks = purpose(app, said, filled(said['body'], const {}, (name) => takes(panel, name)));
      final one = r.answer['presentations'].list.where((one) => same(one['for'].value, asks.value) && !one['slip'].isNull).firstOrNull;
      if (one != null) _own.came(named(panel, said['sign']['came'].text), one['id'].text, one['slip']['says'].text);
    }
  }

  // ---- asking for it --------------------------------------------------------------------------
  /// What goes with a request made from here. `reads`: the answer has the screen in it. `as`: the property of the answer that has the session of
  /// whoever is here from then on, and the screen is theirs: for them nothing of it is here yet.
  Map<String, String> says({bool then = false, bool reads = false, String? as}) {
    final parts = place.parts.toList(), theirs = as != null && RegExp(r'^[\w.-]+$').hasMatch(as);
    return {
      // What reads a screen is noted: this device hears when something of it changes.
      if (app.watch.isNotEmpty && (then || theirs || reads)) 'x-watch': '${app.watch}/${app.noted(this)}',
      if (then) 'x-then': _address(),
      if (theirs) 'x-then-as': '$as ${_address(const [])}',
      // On the screen of what somebody's own device showed, everything is asked on the strength of it.
      if (parts.length > 1 && parts.first == app.view.shell['shown'].text) 'x-appd-presented': parts[1],
    };
  }
  String _path() => [app.kind, place.address].where((one) => one.isNotEmpty).join('/');
  String _address([Iterable<Panel>? had]) {
    final version = app.view.shell['version'].text, has = [if (version.isNotEmpty) 'shell=$version', for (final one in had ?? _had.values) '${one.key}=${one.version}'];
    return has.isEmpty ? _path() : asking(_path(), {'have': has.join('|')});
  }
  Future<void>? _reading;
  Over? _over;
  bool _again = false;
  /// Ask for it again. One read at a time: what is asked for meanwhile happens right after it.
  Future<void> load({bool quiet = false}) async {
    if (!_awake) return;
    if (_reading != null) { _again = true; return _reading; }
    final over = _over = Over(), done = _reading = _read(over, quiet);
    await done;
    if (over.isOver) return;
    _reading = null;
    if (_again) { _again = false; return load(quiet: quiet); }
  }
  Future<void> _read(Over over, bool quiet) async {
    final by = app.stamp();
    try {
      final r = await app.ask('GET', _address(), on: this, reads: true, over: over, quiet: quiet);
      if (over.isOver) return;
      // An address no screen is at is answered as a screen too: one that says so.
      if (r.ok || r.body['screen'].isObject) { take(r.body, r.session, by, alone: r.alone); } else if (r.away) { _cutOff(); }
    } catch (_) { if (!over.isOver) _cutOff(); /* the watch or the next press tries again */ }
  }
  /// It cannot be asked for. What is there stays, unless it was somebody else's.
  void _cutOff() { if (view.state == ScreenState.opening || _whose != app.session) _say(const ScreenView(state: ScreenState.away)); }
  Timer? _pending, _retrying;
  int _tries = 0;
  void soon({bool quiet = false}) { _pending?.cancel(); _pending = Timer(const Duration(milliseconds: 40), () => load(quiet: quiet)); }
  /// Somebody else looks at it from now on: nothing of it is theirs.
  void forget() {
    _stops(); _again = false; _had = {}; _lists.clear(); _values.clear(); _others.clear(); _own.forget(); _speaks.clear(); _mayCome.clear();
    _pending?.cancel(); _retrying?.cancel(); _renew(const []);
    _say(const ScreenView());
  }

  /// The screen, as it was `by` then. (Not if it was asked for by somebody else, before they signed in or out: then it is asked for.)
  bool take(Json said, String session, int by, {required bool alone}) {
    if (session != app.session) { unawaited(load()); return false; }
    _retrying?.cancel();
    final panels = said['panels'].list, had = _had;
    // A panel that failed on the way is asked for again: in a second, then less often.
    if (panels.any((one) => one['failed'].isTrue)) { _retrying = Timer(again(min(1000.0 * pow(2, _tries++), 15000)), load); } else { _tries = 0; }
    String keyOf(Json one) => '${one['from'].text}#${one['id'].text}';
    // What is said to be the same is here no more: it is asked for again, by what is here now.
    final shell = said['shell'], other = shell['same'].isTrue && shell['version'].text != app.view.shell['version'].text;
    if (other || panels.any((one) => one['same'].isTrue && !had.containsKey(keyOf(one)))) { _had = {}; unawaited(load()); return false; }
    // The application hands out a session only when the request came with none it knows: take it. (Was there one, it is over, and what is here
    // was whoever's that was: it is asked for anew. But a device that is cut off may only not know whose it is.)
    final token = said['session']['token'].text;
    if (token.isNotEmpty && !(alone && session.isNotEmpty)) { final who = app.view.who; unawaited(app.signed(token)); if (who != app.view.who) return false; soon(); }
    app.presses.caughtUp(this, by);
    final all = <String, Panel>{};
    for (final one in panels) {
      final key = keyOf(one), was = had[key];
      all[key] = one['same'].isTrue ? _alive(was!, was._said, was.pieces) : _alive(was, one, _whole(key, one['blocks'].list));
    }
    for (final list in _lists.values) { for (final part in list.parts) { part.stale = true; } }
    // What is left out because this device is cut off stays, where it was, if it is on the page already: it is not gone.
    final shown = [...all.values], order = [...had.keys], screen = said['screen']; var away = false;
    for (final key in screen['away'].list.map((one) => one.text)) {
      final was = had[key];
      if (was == null) { away = true; continue; }
      shown.insert(min(order.indexOf(key), shown.length), all[key] = _alive(was, was._said, was.pieces));
    }
    _had = all; _whose = app.session;
    final first = !app.view.ready; app.heard(said);
    _say(ScreenView(state: screen['name'].text.isEmpty ? ScreenState.missing : away ? ScreenState.away : ScreenState.here, title: screen['title'].text, gap: screen['gap'].number, padding: screen['padding'].number, panels: shown));
    for (final key in [..._lists.keys]) { unawaited(_parts(key)); }
    for (final id in _speaks.keys) { unawaited(app.hands.asks(id)); }
    unawaited(_answers());
    // Only now is it known that this is the screen of what a device showed, on whose strength it is asked.
    final showed = app.view.shell['shown'].text;
    if (first && showed.isNotEmpty && place.parts.firstOrNull == showed) { unawaited(load()); return true; }
    if (isShown) _lives();
    return true;
  }

  // ---- lists that go on -----------------------------------------------------------------------
  final _lists = <String, _List>{};
  final _asks = <String, Over>{};
  void _stops() { _over?.end(); _reading = null; for (final one in _asks.values) { one.end(); } _asks.clear(); }
  /// What a panel shows: in its list, all that was asked for besides. That goes by `key`: where none is as it was, the list begins anew.
  List<Json> _whole(String key, List<Json> said) {
    final it = _longer([for (final one in said) one.value])?['scroll'] as Map?, had = _lists[key];
    if (it == null) { _lists.remove(key); return said; }
    final first = Json(it['children']).list.map((one) => one.value).toList(), there = first.map(_keyed).toSet(), more = it['more'];
    if (had == null || !had.rows.any((one) => _keyed(one) != null && there.contains(_keyed(one)))) return _drawn(_lists[key] = _List(said, first, more));
    if (had.parts.firstOrNull case final next?) { _follows(next, _left(had.first, first), more); } else { had.more = more; }
    had..said = said..first = first;
    return _drawn(had);
  }
  Future<void> more(String key) async { final list = _lists[key]; if (list != null) { list.wanted = true; return _parts(key); } }
  void sees(String key, Iterable<String> keys) { final list = _lists[key]; if (list != null) { list.seen = keys.toSet(); unawaited(_parts(key)); } }
  /// Ask for what is wanted of a list, one part after the other: again for those in sight that may be another way by now, then for the next.
  Future<void> _parts(String key) async {
    if (_asks.containsKey(key)) return;
    final over = _asks[key] = Over();
    for (_List? list; (list = _lists[key]) != null;) {
      final it = list!, parts = it.parts, i = parts.indexWhere((part) => part.stale && part.blocks.any((one) => it.seen.contains(_keyed(one)))), part = i < 0 ? null : parts[i];
      final ask = part != null ? part.ask : it.wanted ? it.more : null;
      if (ask == null) break;
      Answered? r;
      try { r = await app.ask('GET', asking(_path(), {'panel': _had[key]!.id, 'part': 'blocks', 'more': ask}), on: this, reads: true, quiet: true, over: over); } catch (_) { /* nobody answered */ }
      if (over.isOver) return;
      // (With no connection nothing comes. What is there stays, and is asked for again when something is heard of.)
      if (r == null || !r.ok || r.body.value is! List) { it.wanted = false; break; }
      if (_lists[key] != it || !same(ask, part != null ? part.ask : it.more)) continue;
      final blocks = [for (final piece in r.body.list) ...piece['blocks'].list.map((one) => one.value)], next = r.body.list.where((piece) => !piece['more'].isNull).firstOrNull?['more'].value;
      if (part == null) { parts.add(_Part(ask, blocks)); it..more = next..wanted = false; } else {
        if (next != null && i + 1 < parts.length) { _follows(parts[i + 1], _left(part.blocks, blocks), next); } else { parts.length = i + 1; it.more = next; }
        part..blocks = blocks..stale = false;
      }
      final was = _had[key];
      if (was != null) _shows({key: _alive(was, was._said, _drawn(it))});
    }
    _asks.remove(key);
  }

  // ---- its buttons ----------------------------------------------------------------------------
  /// A panel as it is now: the same one where nothing of it is another.
  Panel _alive(Panel? was, Json said, List<Json> pieces, {bool pressed = false}) {
    final now = kept(pieces, was?.pieces) as List, away = app.view.link.down, who = app.view.who;
    bool bare(Json a, Json b) => same({...a.value as Map}..remove('blocks'), {...b.value as Map}..remove('blocks'));
    if (!pressed && was != null && identical(now, was.pieces) && was.away == away && was._who == who && (identical(said.value, was._said.value) || bare(said, was._said))) return was;
    return Panel._(this, said, Json(now).list, away, who);
  }
  void _shows(Map<String, Panel> others) {
    _had.addAll(others);
    _say(ScreenView(state: _now.state, title: _now.title, gap: _now.gap, padding: _now.padding, panels: [for (final panel in _now.panels) _had[panel.key] ?? panel]));
  }
  /// Something is another way with a button, or with the connection.
  void draw() { if (_had.isNotEmpty) _shows({for (final MapEntry(:key, value: was) in _had.entries) key: _alive(was, was._said, was.pieces, pressed: true)}); }

  // ---- while it is shown ----------------------------------------------------------------------
  /// What the pieces on it ask for as long as somebody shows them.
  void _lives() => _renew([for (final panel in view.panels) for (final piece in panel.pieces) if (!piece['renew'].isNull) piece['renew']]);
  final _renewals = <String, Timer>{};
  void _renew(List<Json> wanted) {
    final now = {for (final one in wanted) '${one['method'].word ?? 'POST'} ${one['path'].text}': one};
    _renewals.removeWhere((key, timer) { if (now.containsKey(key)) return false; timer.cancel(); return true; });
    for (final MapEntry(:key, value: one) in now.entries) {
      if (_renewals.containsKey(key)) continue;
      Future<void> once() async {
        if (!app.device.seen) return;
        try { if ((await app.ask(one['method'].word ?? 'POST', one['path'].text, body: const {}, on: this)).ok && app.watch.isEmpty) soon(); } catch (_) { /* asked again in its time */ }
      }
      _renewals[key] = Timer.periodic(Duration(milliseconds: ((one['every'].number ?? 2) * 1000).round()), (_) => once());
      unawaited(once());
    }
  }
}
