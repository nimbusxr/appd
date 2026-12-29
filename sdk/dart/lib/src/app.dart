import 'dart:async';
import 'dart:convert';
import 'dart:math';

import 'device.dart';
import 'json.dart';
import 'link.dart';
import 'node.dart';
import 'place.dart';
import 'press.dart';
import 'screen.dart';
import 'signed.dart';
import 'visit.dart';

/// A way in, for a menu or a row of tabs.
final class Way {
  const Way(this._said, this.to);
  final Json _said;
  /// Where it leads.
  final Place to;
  String get id => '${_said['from'].text}#${_said['id'].text}';
  String get team => _said['team'].text;
  String get label => _said['label'].text;
  String get icon => _said['icon'].text;
  String get badge => _said['badge'].text;
  /// Is this place that way in, or one below it? To mark the one somebody is on.
  bool holds(Place place) => place.within(to);
}
/// What came of asking a device for its owner. [noLock]: it has no way to tell. [none]: the app has no way to ask.
enum Owned { yes, no, noLock, none }
/// What there is to tell. [waiting]: something was pressed three seconds ago, and has no answer yet. It goes with the answer: show it until then,
/// however long that is.
enum Told { done, refused, kept, waiting, unreachable, denied, unlocked, unasked, read, unread, notAnAddress }
/// The last thing to tell the person, for an app that has one place for that. [said] is the application's own wording, when it gave one.
final class Notice { Notice(this.what, this.said) : at = DateTime.now(); final Told what; final String? said; final DateTime at; }
/// The connection. [down]: the device answers by itself, because the origin cannot be reached or has yet to hear what was done here without it.
/// [ready]: it could, as things are now. [waiting]: changes made here that are still to be sent. [unapplied]: such that could not be applied in the end.
final class Link { const Link({this.down = false, this.ready = false, this.waiting = 0, this.unapplied = 0}); final bool down, ready; final int waiting, unapplied; }
/// The application, whichever of its screens is shown.
final class AppView {
  const AppView({this.ready = false, this.shell = const Json(null), this.ways = const [], this.link = const Link(), this.notice, this.who = 0, this.asked = false});
  /// False until the first answer.
  final bool ready;
  /// What the application says of itself: `kind`, `brand`, `accent`, `theme`, `media`, …
  final Json shell;
  final List<Way> ways;
  final Link link;
  final Notice? notice;
  /// Another number each time somebody signs in or out: what was typed before was somebody else's.
  final int who;
  /// Somebody is being asked something, by the app or by the device: nothing comes to lie over that.
  final bool asked;
  AppView _with({bool? ready, Json? shell, List<Way>? ways, Link? link, (Notice?,)? notice, int? who, bool? asked}) =>
    AppView(ready: ready ?? this.ready, shell: shell ?? this.shell, ways: ways ?? this.ways, link: link ?? this.link, notice: notice == null ? this.notice : notice.$1, who: who ?? this.who, asked: asked ?? this.asked);
}

/// An answer to a request. `then`: the screen that was asked for with it. `away`: nobody there can say, now. `pending`: this device did it by
/// itself, and the origin has yet to agree; its name among those. `alone`: a device said it that could not reach the origin. `session`: who asked. `key`: which
/// change it is.
final class Answered {
  const Answered(this.status, this.body, this.answer, this.then, this.away, this.pending, this.session, this.key, {required this.alone});
  final int status; final Json body, answer, then; final bool away, alone; final String? pending; final String session, key;
  bool get ok => status >= 200 && status < 300;
}

/// A change that is about to be sent. `said`: its body as it is sent. `key`: its own, from the first time that it is sent.
final class Sends { Sends(this.method, this.path, this.said, {this.lasts = false, this.key}); final String method, path; final String? said; final bool lasts; String? key; }

/// How long to wait before asking again: about this long, and never as long as everybody else who was refused in the same moment, or all of
/// them would be back in the same moment too. `said`: for how many seconds whoever refused wants to be left alone, where that is more than a moment.
Duration again(num wait, [String? said]) {
  final asked = double.tryParse(said ?? '') ?? 0, any = Random().nextDouble();
  return Duration(milliseconds: (asked > 1 ? asked * 1000 * (1 + any) : wait * (0.5 + any)).round());
}
/// For how long a change whose answer was lost is still that change, when it is sent again.
const _lasts = Duration(hours: 12);
/// So many screens are kept, for whoever goes back to one.
const _kept = 40;

/// The application at an address, as whoever is signed in on this device sees it.
final class AppdApp {
  /// `at`: where the application's shell is, "https://library.example/library/main/desk", or a screen below it, which is the first then ([start]). The same behind "/@node" where a machine that
  /// carries the application answers for it. [node]: the one this app carries itself ([Node.start]).
  AppdApp(String at, {required this.device, this.node}) : _at = Uri.parse(at) {
    final all = _at.pathSegments.where((one) => one.isNotEmpty).toList(), node = all.isNotEmpty && all[0].startsWith('@') ? all.removeAt(0) : '';
    final [app, scope, kind, ...] = [...all, '', '', '']; _below = Place.of(all.skip(3));
    _own = '${node.isEmpty ? '' : '/$node'}/${Place.written(app)}/${Place.written(scope)}/'; this.kind = Place.written(kind);
    base = this.node == null ? _own : '/@${this.node!.name}$_own';
    this.scope = scope; _component = '$scope/$kind'; _from = '${_at.origin} $app/$scope/$kind:'; _node = this.node?.name ?? (node.isEmpty ? '' : node.substring(1));
    session = device.recall('${_from}session');
    // Without a watch (it could not be opened, or it broke), what is shown is asked for now and then.
    _now = Timer.periodic(const Duration(seconds: 3), (_) { if (watch.isEmpty && device.seen) _load(quiet: true); });
    unawaited(_listen()); unawaited(_check());
  }
  final Device device; final Node? node;
  /// Where it is for everybody, and whom this app asks: the node it carries, or the origin.
  final Uri _at; late final Uri _to = node == null ? _at : Uri.parse(node!.origin);
  /// What every request to the node carries. It is for the node, and nobody else is sent it.
  late final Map<String, String> _word = {if (node != null) 'x-appd-word': node!.word};
  late final String base, kind, _own, _component, _from; late final Place _below;
  /// The scope of the application that this is.
  late final String scope;
  late String _node;
  /// This device carries the application, and so can sign for whoever is here, and read what another one signed.
  bool get carries => _node.isNotEmpty;
  late final Timer _now;
  bool _closed = false;

  /// What there is to say of the application, now. A new object each time something in it changed.
  AppView view = const AppView();
  /// Something that was pressed leads there, and whoever pressed it is still on that screen. How to go is the app's to say.
  void Function(Place)? onGo;
  /// How the device is asked for its owner before a press that wants that (`"owner": "To lend this book"`): the app's to say. While there is
  /// none, no such press happens.
  Future<Owned> Function(String reason)? owner;
  /// How the person is asked whether they agree to a sentence, before this device signs something for them (`"sign"` of a button): over everything
  /// else there is on the screen, and the app's to say. While there is none, nothing is signed.
  Future<bool> Function(String sentence)? agree;

  /// How this app takes somebody to an address outside and back, for a button that leads to one (`"visit"`: to pay, to sign a paper): the app's to
  /// say. While there is none, nothing of such a button is done.
  Visits? get visits => _visits;
  Visits? _visits;
  set visits(Visits? it) { _visits = it; if (it != null) unawaited(presses.returns(it)); }
  /// What was pressed before somebody was led outside, written down until they are back.
  String get note => device.recall('${_from}visit');
  set note(String note) => unawaited(Future.sync(() => _keep('visit', note)));

  late final presses = Presses(this);
  /// Whose this is: a bearer token, or nobody's yet.
  late String session;
  String watch = '';
  final _listeners = <void Function()>{};
  /// The last screens there were, by their places: the one that was asked for last is the last.
  final _screens = <Place, Screen>{};
  /// Those that somebody shows, or is about to: they are as they are now.
  final _awake = <Screen>{};

  /// Hear of whatever changes in [view], until what this returns is called.
  void Function() listen(void Function() changed) { _listeners.add(changed); return () => _listeners.remove(changed); }
  void _say(AppView next) { view = next; for (final changed in [..._listeners]) { changed(); } }
  /// `who` it is for, where that was asked for before: whoever is here instead of them by now is told nothing.
  void tell(Told what, [String? said, int? who]) { if (who == null || who == view.who) _say(view._with(notice: (Notice(what, said),))); }
  /// What somebody waits for and was told so, and when this device last found that it has no connection.
  final _slow = <Object>{};
  DateTime? _cut;
  /// Somebody waits for `it`, `since` then, and nobody answers yet: they are told so, once. A device that knows of no connection said that, which is
  /// more, and this is not said after it.
  void slows(Object it, DateTime since, int who) {
    if (who != view.who || view.link.down || !(_cut?.isBefore(since) ?? true) || !_slow.add(it)) return;
    tell(Told.waiting);
  }
  /// Nobody waits for that any more.
  void over(Object it) { if (_slow.remove(it) && _slow.isEmpty) hush(const {Told.waiting}); }
  /// It is not so any more, if that was the last there was to say.
  void hush(Set<Told> whats) { if (whats.contains(view.notice?.what)) _say(view._with(notice: (null,))); }
  /// Asks for the device's owner. What is pressed while somebody is asked already does not count, nor a yes for somebody who is not here any more.
  Future<bool> owns(String reason) async {
    if (view.asked) return false;
    final who = view.who, says = await _asks(owner, reason) ?? Owned.none;
    if (who != view.who) return false;
    switch (says) { case Owned.yes: return true; case Owned.no: tell(Told.denied); case Owned.noLock: tell(Told.unlocked); case Owned.none: tell(Told.unasked); }
    return false;
  }
  /// Asks whether they agree to a sentence, in the same way: only a yes is one.
  Future<bool> agrees(String sentence) async {
    if (view.asked) return false;
    final who = view.who, says = await _asks(agree, sentence);
    if (says == null && who == view.who) tell(Told.unasked);
    return says == true && who == view.who;
  }
  /// (Where asking fails, there is no way to ask.)
  Future<T?> _asks<T>(Future<T> Function(String)? question, String said) async {
    if (question == null) return null;
    _say(view._with(asked: true));
    try { return await question(said); } catch (_) { return null; } finally { _say(view._with(asked: false)); }
  }
  /// What another device handed over ([Handed.isOne]): this one reads it, checks it, and opens the application's screen for it.
  Future<void> read(String text) => reads(this, text);
  late final hands = Hands(this);
  Iterable<Screen> get _all => {..._screens.values, ..._awake};
  /// More is known of what was agreed to under this id: whatever speaks of it is drawn again.
  void speaks(String id) { for (final it in _all) { it.speaks(id); } }
  /// The other device answered something. Where that was signed, if it was here.
  Screen? answered(String id, String says) => _all.where((it) => it.answered(id, says)).firstOrNull;
  /// It is not used any more: nothing is asked for again.
  void close() { _closed = true; _now.cancel(); for (final one in _awake) { one.forget(); } }

  // ---- places and screens -----------------------------------------------------------------------
  /// Where the application begins.
  final Place home = Place('');
  /// Where it was opened: there too, or at the screen that its address said.
  Place get start => _whole(_below);
  /// The place that a link leads to, for the app to show. Where that is no screen of this application's, the person is told, and it is null.
  Place? follow(FromLink link) { final to = place(link.at); if (to == null) tell(Told.notAnAddress); return to; }
  /// The place at an address of this application; null for an address of another.
  Place? place(Uri link) {
    if (link.host.isEmpty || !(link.isScheme('http') || link.isScheme('https'))) return null;
    final parts = link.path.split('/').where((one) => one.isNotEmpty).toList(), mine = '$_own$kind'.split('/').where((one) => one.isNotEmpty).toList();
    if (link.origin != _at.origin || parts.length < mine.length || !Iterable<int>.generate(mine.length).every((i) => Place.read(parts[i]) == Place.read(mine[i]))) return null;
    return _whole(Place(parts.skip(mine.length).join('/')));
  }
  Place _whole(Place place) => place.address == view.shell['home'].text ? home : place;
  /// The place that something leads to which leaves parts of it open, "book/{id}": each is that property of what is given.
  Place to(Place way, Json values) => _whole(way.filled(values));
  /// The screen at a place, the same object for everybody who asks for that place. It is asked for at once, and is as it is now while somebody
  /// shows it ([Screen.listen]). Whoever goes back to one finds what it had, at once: the last ones are kept, and none for whoever signs in or out.
  Screen screen(Place place) {
    final at = _whole(place), it = _screens.remove(at) ?? Screen(this, at);
    _screens[at] = it; it.opens();
    return it;
  }
  void opens(Screen it) { _awake.add(it); _screens.putIfAbsent(it.place, () => it); }
  void left(Screen it) { _awake.remove(it); presses.left(it); _seen = [for (final one in _seen) one?.$1 == it ? null : one]; _keeps(_kept); }
  /// No more than so many screens, but those that are shown.
  void _keeps(int most) { for (final MapEntry(:key, :value) in [..._screens.entries]) { if (_screens.length > most && !_awake.contains(value)) _screens.remove(key); } }
  /// What is shown may be another now. `fresh`: not this one.
  void stale(Screen? fresh, {bool quiet = false}) { for (final it in _awake) { if (it != fresh) it.soon(quiet: quiet); } }
  void _load({bool quiet = false}) { for (final it in [..._awake]) { unawaited(it.load(quiet: quiet)); } }
  /// What a screen's answer says of the application.
  Object? _nav = const [];
  void heard(Json said) {
    final shell = said['shell']['same'].isTrue ? view.shell.value : kept(said['shell'].value ?? const {}, view.shell.value), nav = kept(said['nav'].value ?? const [], _nav);
    if (view.ready && identical(shell, view.shell.value) && identical(nav, _nav)) return;
    _nav = nav;
    // (Opened by its name before anybody said that it is where the application begins, that screen is the one there.)
    final begins = _screens.remove(Place(Json(shell)['home'].text));
    if (begins != null) _screens[home] = begins;
    _say(view._with(ready: true, shell: Json(shell), ways: [for (final way in Json(nav).list) Way(way, way['to'].text == Json(shell)['home'].text ? home : Place(way['to'].text))]));
  }
  int _stamps = 0;
  /// Which came first: a number for each thing that happens, a later one's higher.
  int stamp() => ++_stamps;

  // ---- asking -----------------------------------------------------------------------------------
  FutureOr<void> _keep(String name, String value) => device.keep('$_from$name', value);
  /// Whose this is from now on. Of whoever it was nothing is on it any more, at once, and what this device was given for them is deleted: then
  /// it is asked for what is there for whoever it is now. `fresh`: they have this screen already, it came with the answer that let them in.
  Future<void> signed([String token = '', Screen? fresh]) async {
    final was = session; if (token == was) return;
    session = token; unawaited(Future.sync(() => _keep('session', token)));
    // (A key counts only for whoever sent it: asked again in another's name, a change would be done once more.)
    presses.forget(); unawaited(Future.sync(() => _keep('unanswered', '')));
    if (was.isNotEmpty) await _forgets(fresh);
    // (A node hears who is here by what they ask it. That is little, for all of it is there.)
    if (_node.isNotEmpty) fresh?.soon(quiet: true);
  }
  Future<void> _forgets(Screen? fresh) async {
    hands.forget();
    for (final it in [..._screens.values]) { if (!_awake.contains(it)) it.forget(); }
    _keeps(0); _slow.clear(); for (final it in _awake) { it.forget(); }
    // (The ways in stay, or the page would jump: without what they say of somebody. Which there are the next answer says.)
    _nav = const [];
    _say(view._with(who: view.who + 1, notice: (null,), ways: [for (final way in view.ways) Way(Json({...way._said.value as Map}..remove('badge')..remove('mode')), way.to)]));
    if (_node.isNotEmpty) { try { await _send('POST', '/_edge/nodes/${Place.written(_node)}/leave', const {}, null); } catch (_) { /* it is away itself */ } }
    for (final it in _awake) { if (it != fresh) unawaited(it.load()); }
  }
  Future<Heard> _send(String method, String path, Map<String, String> headers, String? body, {Over? over}) => device.ask(method, Uri.parse('${_to.origin}$path'), {...headers, ..._word}, body, over: over);
  /// The last change asked for at each path, while it has no answer: written down, with its key, before it is sent. Sent again, even after the
  /// app was closed, it is the same change, and not one more; unless something else was asked for there since. Several, where they went in one
  /// request: nobody knows of any of them whether it was done.
  Map<String, List<Json>> _unanswered() {
    final least = DateTime.now().subtract(_lasts).millisecondsSinceEpoch;
    return {for (final (path, had) in Json.of(device.recall('${_from}unanswered')).entries) path: [for (final one in had.isObject ? [had] : had.list) if ((one['at'].number ?? 0) > least) one]}..removeWhere((_, had) => had.isEmpty);
  }
  FutureOr<void> _unanswer(Map<String, List<Json>> all) => _keep('unanswered', all.isEmpty ? '' : jsonEncode(all));
  /// Each of these gets the key it is sent with, and those that last are written down: what this returns is over once they are.
  Future<void>? _keyed(List<Sends> sends) {
    final all = _unanswered(), these = <String>{}; var noted = false;
    for (final one in sends) {
      final had = all[one.path] ?? const <Json>[], what = '${one.method} ${one.said ?? ''}', anew = one.key == null;
      final it = !one.lasts ? null : had.where((it) => anew ? it['what'].text == what && !these.contains(it['key'].text) : it['key'].text == one.key).lastOrNull;
      final key = one.key ??= it == null ? device.key() : it['key'].text, now = Json({'what': what, 'key': key, 'at': DateTime.now().millisecondsSinceEpoch});
      these.add(key);
      if (it == null && !(one.lasts && anew)) continue;
      all[one.path] = it == null ? [...had.where((it) => these.contains(it['key'].text)), now] : [for (final it in had) it['key'].text == key ? now : it];
      noted = true;
    }
    return noted ? Future.sync(() => _unanswer(all)) : null;
  }
  /// These have their answers. One that a device kept and has not done yet (202), or of which nobody knows how far it got, asked for again, is still that change; and what was asked for
  /// before one of them, at the same path, is over either way.
  void _told(List<Sends> sends, List<Answered> answers) {
    final all = _unanswered(); var less = false;
    for (final (n, r) in answers.indexed) {
      final one = sends[n], had = all[one.path] ?? const <Json>[], i = one.lasts && !r.away ? had.indexWhere((it) => it['key'].text == one.key) : -1;
      final left = i < 0 ? had : had.skip(r.status == 202 || isUnknown(r.answer) ? i : i + 1).toList();
      if (left.length == had.length) continue;
      less = true; if (left.isEmpty) { all.remove(one.path); } else { all[one.path] = left; }
    }
    if (less) unawaited(Future.sync(() => _unanswer(all)));
  }
  /// Ask, and ask again while nobody is there to answer: what holds this application is being taken over by another process, or another region.
  /// That takes seconds, or half a minute. What else answers in appd's place (a page to sign in to a network, a firewall, a proxy that says when
  /// everything is back) is nobody: only appd knows what became of a request.
  Future<Heard> _persist(int who, Future<Heard> Function() send, bool quiet, Over? over) async {
    final since = DateTime.now(), until = since.add(const Duration(minutes: 1));
    try { for (var wait = 300.0; ; wait = min(wait * 1.6, 2500)) {
      Heard? r; Object failure = const FormatException('this is no answer of appd\'s');
      try { r = await send(); } catch (e) { failure = e; }
      if (over?.isOver ?? false) throw failure;
      if (r != null && !r.headers.containsKey('x-appd')) r = null;
      final later = r?.headers['retry-after'];
      if (r != null && later == null) return r;
      if (DateTime.now().isAfter(until)) { if (r != null) return r; throw failure; }
      if (_closed) throw failure;
      if (wait > 700 && !quiet) slows(send, since, who);
      await Future<void>.delayed(again(wait, later));
      if (_closed || (over?.isOver ?? false)) throw failure;
    } } finally { this.over(send); }
  }
  /// Ask a route of the application, as whoever is here. To press a button is the way to do what an action says; this is for what an app has to
  /// know that no panel told it. Where somebody else is here before it is answered, it fails, as it does where nobody answers.
  Future<Answered> ask(String method, String path, {Object? body, Screen? on, bool then = false, String? as, bool reads = false, bool lasts = false, bool quiet = false, Over? over, String? key}) async {
    // A change has a key of its own: sent again with it, it still happens once. (What is said to sign in is not written down; signing in twice does no harm.)
    final session = this.session, who = view.who, one = Sends(method, path, body == null ? null : sent(body), lasts: lasts, key: key), noted = looksOnly(method) ? null : _keyed([one]);
    if (noted != null) await noted;
    final r = await _asked(who, session, method, '$base${_bare(path)}', one.said, {...?on?.says(then: then, as: as, reads: reads), 'idempotency-key': ?one.key}, quiet: quiet, over: over);
    final all = Json.of(r.body), both = (then || as != null) && all.has('answer') && all.has('then'), answer = both ? all['answer'] : all;
    final away = r.headers.containsKey('retry-after') || answer['error']['code'].text == 'OFFLINE';
    final answered = Answered(r.status, all, answer, both ? all['then'] : const Json(null), away, r.headers['x-appd-pending'], session, one.key ?? '', alone: r.headers.containsKey('x-appd-offline'));
    if (lasts) _told([one], [answered]);
    if (who != view.who) throw StateError('somebody else is here now');
    return answered;
  }
  String _bare(String path) => path.startsWith('/') ? path.substring(1) : path;
  /// Whether several changes may go in one request: until somebody is asked who does not take them, and then not before the app is opened again.
  bool joins = true;
  /// Several changes in one request, done in their order (framework/core/src/together.rs): an answer for each, as if it had been asked for by
  /// itself. Fewer: the rest was not begun. None: these are to be sent one by one, under the keys they have by now.
  Future<List<Answered>> together(List<Sends> sends, {required Screen on, required bool then}) async {
    final session = this.session, who = view.who, noted = _keyed(sends), parts = base.split('/')..removeLast(), scope = parts.removeLast();
    if (noted != null) await noted;
    final said = jsonEncode({'scope': scope, 'asks': [for (final one in sends) {'key': one.key, 'method': one.method, 'path': '/${_bare(one.path)}', 'body': ?one.said}]});
    final r = await _asked(who, session, 'POST', '${parts.join('/')}/_together', said, on.says(then: then), quiet: true), all = Json.of(r.body), each = all['answers'];
    if (who != view.who) throw StateError('somebody else is here now');
    if (each.value is! List) {
      if (r.headers.containsKey('retry-after')) throw StateError('nobody is there to answer');
      // (An appd that knows nothing of it takes it for an address where nothing is.)
      if (r.status == 404) joins = false;
      return const [];
    }
    final answers = [for (final (n, it) in each.list.indexed) Answered(it['status'].whole ?? 0, it['answer'], it['answer'], n == each.list.length - 1 ? all['then'] : const Json(null), it['answer']['error']['code'].text == 'OFFLINE', it['headers']['x-appd-pending'].word, session, sends[n].key!, alone: r.headers.containsKey('x-appd-offline'))];
    _told(sends, answers);
    return answers;
  }
  /// One request, until somebody answers it.
  Future<Heard> _asked(int who, String session, String method, String path, String? said, Map<String, String> more, {bool quiet = false, Over? over}) async {
    final headers = {'accept': 'application/json', ...more, if (session.isNotEmpty) 'authorization': 'Bearer $session', if (said != null) 'content-type': 'application/json'};
    final r = await _persist(who, () => _send(method, path, headers, said, over: over), quiet, over);
    // Answered by a device that could not reach the origin.
    if (r.headers.containsKey('x-appd-offline')) { if (_node.isEmpty) _node = 'default'; _recheck(); } else if (view.link.down) { _recheck(); }
    return r;
  }
  /// Something this device did by itself, and what the origin makes of it. `body`: as the button says it, for the names of its inputs.
  Change agreed(String id, Json body) => Change(id, () async {
    for (var wait = 1000.0; ; wait = min(wait * 1.5, 10000)) {
      // The device says what became of what whoever is signed in did, and of nobody else's.
      final by = session; Heard? said;
      try { said = await _send('GET', '${base}_changes', {if (by.isNotEmpty) 'authorization': 'Bearer $by'}, null); } catch (_) { /* it is away itself */ }
      if (by != session) return const Unreachable();
      final it = said == null ? null : Json.of(said.body)['changes'].list.where((one) => one['id'].text == id).firstOrNull;
      if (said != null && it == null && said.status < 500) return const Unreachable();
      switch (it?['state'].text) {
        case 'applied' || 'settled': return Done(it!['answer']);
        case 'refused' when isUnknown(it!['answer']): return Unreachable(said: it['answer']['error']['message'].word);
        case 'refused': return Refused(it!['status'].whole ?? 0, said: it['reason'].word, why: it['answer']['error']['why'].word, fields: inputs(it['answer'], body));
      }
      await Future<void>.delayed(Duration(milliseconds: wait.round()));
    }
  });

  // ---- hearing that something changed -----------------------------------------------------------
  /// The screens that are watched. Each has a name of its own among them, which the next one gets when nobody shows it any more, and a number: a
  /// read of the one that had the name before says nothing of this one.
  List<(Screen, int)?> _seen = [];
  int _reads = 0;
  String noted(Screen on) {
    var i = _seen.indexWhere((one) => one?.$1 == on);
    if (i < 0) { i = _seen.indexOf(null); if (i < 0) { i = _seen.length; _seen.add(null); } _seen[i] = (on, ++_reads); }
    return 'screen${i == 0 ? '' : i};n=${_seen[i]!.$2}';
  }
  Future<void> _listen() async {
    for (var wait = 500; !_closed; wait = min(wait * 2, 8000)) {
      try {
        await for (final text in device.hear(Uri.parse('${_to.origin.replaceFirst('http', 'ws')}${base}_watch'), _word)) {
          final said = Json.of(text), name = said['watch'].text;
          if (_closed) return;
          if (!said['link'].isNull) _recheck();
          if (name.isNotEmpty) { watch = name; wait = 250; _load(); }
          else if (said['changed'].value is List) { for (final one in said['changed'].list) { final i = int.tryParse(one.text.substring(6)) ?? 0; if (i < _seen.length) _seen[i]?.$1.soon(); } }
          else { stale(null); }
        }
      } catch (_) { /* the line is gone, or was never there */ }
      watch = ''; if (_closed) return;
      await Future<void>.delayed(again(wait));
    }
  }
  Timer? _checking;
  void _recheck() { _checking?.cancel(); _checking = Timer(const Duration(milliseconds: 60), _check); }
  /// A machine that carries the application goes on answering when it cannot reach the origin, and keeps what was done to send later: how that is.
  Future<void> _check() async {
    if (_node.isEmpty) return;
    Json said;
    try { final r = await _send('GET', '/_edge/nodes/${Place.written(_node)}', const {}, null); said = r.status == 200 ? Json.of(r.body) : const Json(null); } catch (_) { return; }
    if (said.isNull) return;
    int count(String name) => said['outbox'][name].whole ?? 0;
    final was = view.link, link = Link(down: said['link'].text == 'down', ready: said['behind'].value == false && said['components'].list.any((one) => one.text.startsWith('$_component ')), waiting: count('pending'), unapplied: count('refused') + count('held'));
    if (link.down) { _cut = DateTime.now(); _slow.clear(); hush(const {Told.waiting}); }
    if ((link.down, link.ready, link.waiting, link.unapplied) != (was.down, was.ready, was.waiting, was.unapplied)) _say(view._with(link: link));
    // (What is only there with no connection.)
    if (link.down != was.down) { for (final it in _awake) { it.draw(); } }
  }
}
