// An app of a library's desk, on a device that is made up: what it asks for is written down, and a test says what the answer is.
import 'dart:async';
import 'dart:convert';

import 'package:appd/appd.dart';
import 'package:test/test.dart';

const lend = {'label': 'Lend', 'method': 'POST', 'path': '/loans', 'body': {'book': {r'$value': 'book'}, 'to': {'name': {r'$value': 'reader'}}, 'desk': 'one'}, 'done': '{book} is lent'};
Map<String, Object?> desk([String text = 'home', String name = 'home']) => {
  'shell': {'kind': 'desk', 'brand': 'Library', 'home': 'home'}, 'nav': [], 'screen': {'name': name, 'title': text},
  'panels': [{'from': 'main/books', 'id': 'said', 'version': text, 'blocks': [{'text': text}, {'action': lend}, {'action': {'label': '1', 'method': 'POST', 'path': '/keys', 'body': {'key': 1}, 'each': true}}, {'action': {'label': 'Find', 'method': 'GET', 'path': '/books', 'body': {'find': {r'$value': 'find'}}}}, {'action': {...lend, 'path': '/quick', 'owner': 'To lend this'}}, {'action': {'label': 'Write to all', 'method': 'POST', 'path': '/letters', 'aside': true}}]}],
};
const refused = {'error': {'code': 'REFUSED', 'message': 'That does not work', 'why': 'held', 'fields': {'book': 'Nobody has it', 'to.name': 'Who is that?', 'due': 'Not before today'}}};

/// What was asked, and how it is answered.
class Asked {
  Asked(this.method, this.to, this.headers, this.body);
  final String method; final Uri to; final Map<String, String> headers; final Object? body; final heard = Completer<Heard>();
  String? get key => headers['idempotency-key'];
  String get path => to.path.replaceFirst('/app/main/', '');
  Future<void> says(Object? body, {int status = 200, Map<String, String> headers = const {}}) async { heard.complete(Heard(status, {'x-appd': '1', ...headers}, jsonEncode(body))); await soon(); }
  /// The screen comes along only where it was asked for.
  Future<void> answers(Object? answer, [Object? then, int status = 200, Map<String, String> headers = const {}]) => says(this.headers.containsKey('x-then') ? {'status': status, 'answer': answer, 'then': then} : answer, status: status, headers: headers);
  /// What was asked for together, and an answer for each, or for the first of them.
  List<({String? key, String method, String path, Object? body})> get asks => [for (final one in Json(body)['asks'].list) (key: one['key'].word, method: one['method'].text, path: one['path'].text, body: one['body'].word == null ? null : jsonDecode(one['body'].text))];
  Future<void> each(List<(Object? answer, int status, Map<String, String> headers)> all, [Object? then]) => says({'answers': [for (final (answer, status, headers) in all) {'status': status, 'headers': headers, 'answer': answer}], 'then': headers.containsKey('x-then') ? then : null});
  Future<void> isLost() async { heard.completeError(StateError('nobody')); await soon(); }
}
class Made extends Device {
  final kept = <String, String>{}; final all = <Asked>[];
  @override String recall(String name) => kept[name] ?? '';
  @override void keep(String name, String value) { if (value.isEmpty) { kept.remove(name); } else { kept[name] = value; } }
  @override Future<Heard> ask(String method, Uri to, Map<String, String> headers, String? body, {Over? over}) { final it = Asked(method, to, headers, body == null ? null : jsonDecode(body)); all.add(it); over?.then(() { if (!it.heard.isCompleted) it.heard.completeError(StateError('given up')); }); return it.heard.future; }
  @override Stream<String> hear(Uri to, Map<String, String> headers) => Stream.error(StateError('no line'));
  Iterable<Asked> get changes => all.where((it) => it.method == 'POST');
}
Future<void> soon() => Future<void>.delayed(const Duration(milliseconds: 5));

Future<(AppdApp, Screen, Made)> opened([Made? on]) async {
  final device = on ?? Made(), app = AppdApp('https://library.example/app/main/desk', device: device), home = app.screen(app.home);
  addTearDown(app.close); home.listen(() {}); await soon(); await device.all.last.says(desk()); device.all.clear();
  return (app, home, device);
}
Action button(Screen on, [int which = 1]) => on.view.panels.first.action(on.view.panels.first.pieces[which]['action']);
String drawn(Screen on) => on.view.panels.first.pieces.first['text'].text;
Iterable<String> keys(Made it) => Json.of(it.kept.entries.where((one) => one.key.endsWith('unanswered')).firstOrNull?.value ?? '{}').entries.expand((one) => one.$2.list).map((one) => one['key'].text);

/// A clock for whoever waits for three seconds, which goes by when a test says so. Whatever else waits goes by the real one.
class Clock {
  var _now = Duration.zero; final _all = <_Rung>[];
  T under<T>(T Function() test) => runZoned(test, zoneSpecification: ZoneSpecification(createTimer: (_, parent, zone, after, rings) {
    if (after != const Duration(seconds: 3)) return parent.createTimer(zone, after, rings);
    final one = _Rung(_now + after, rings); _all.add(one); return one;
  }));
  Future<void> passes(int milliseconds) async {
    _now += Duration(milliseconds: milliseconds);
    for (final one in [..._all]) { if (one.isActive && one.at <= _now) { one.cancel(); one.rings(); } }
    await soon();
  }
}
class _Rung implements Timer {
  _Rung(this.at, this.rings); final Duration at; final void Function() rings;
  @override bool isActive = true; @override int get tick => 0;
  @override void cancel() => isActive = false;
}
bool waits(AppdApp app) => app.view.notice?.what == Told.waiting;
