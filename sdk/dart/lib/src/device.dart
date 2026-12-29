import 'dart:async';
import 'dart:convert';
import 'dart:io';
import 'dart:math';

/// What came back for a request.
final class Heard {
  const Heard(this.status, this.headers, this.body);
  final int status;
  /// By their names in small letters.
  final Map<String, String> headers;
  final String body;
}

/// How something that was begun is given up.
final class Over {
  bool isOver = false;
  final _on = <void Function()>[];
  void end() { if (isOver) return; isOver = true; for (final one in _on) { one(); } _on.clear(); }
  void then(void Function() does) => isOver ? does() : _on.add(does);
}

/// What the SDK asks of whatever it runs on. [Files] is a phone, or anything else that has files and a network; a test hands in one of its own.
abstract class Device {
  /// What was kept under a name, or "". Whoever is signed in is among it, as "…:session", and what they typed before they were led outside, as "…:visit":
  /// both belong where a password would be kept ([Safe]).
  String recall(String name);
  /// Keep it for the next time the app runs; "" is to keep nothing. A change is sent once that is over: sent again after the app was closed,
  /// it is still that one change.
  FutureOr<void> keep(String name, String value);
  /// What only this device knows under a name: what `makes` says, the first time. null where it cannot be kept as a password would be.
  Future<String?> secret(String name, String Function() makes) async { final had = recall(name); if (had.isNotEmpty) return had; final made = makes(); await keep(name, made); return made; }
  /// Send a request. It throws where nobody answers, or it was given up.
  Future<Heard> ask(String method, Uri to, Map<String, String> headers, String? body, {Over? over});
  /// Hear what is said at an address, for as long as the line holds: the stream ends with it.
  Stream<String> hear(Uri to, Map<String, String> headers);
  /// Does anybody see the app? Nobody is asked now and then for one that is out of sight.
  bool seen = true;
  /// Another change is known by this: 32 digits that nobody can guess.
  String key() { final any = Random.secure(); return [for (var i = 0; i < 16; i++) any.nextInt(256).toRadixString(16).padLeft(2, '0')].join(); }
}

/// Where a device keeps what no other app may read, and no backup carries away: a phone's Keychain, or what its Keystore has sealed. It is one text,
/// for all of it; "" where nothing was kept yet.
abstract interface class Safe {
  Future<String> read();
  Future<void> write(String all);
}

/// A device with files and a network. What is kept is in one file in a folder of the app's own, and what is secret in the [Safe].
final class Files extends Device {
  Files._(Directory folder, this._safe) : _file = File('${folder.path}/appd.json');
  /// Without a safe the secrets are in the file as well: that is for a program somebody runs for themselves, and for a test.
  static Future<Files> open(Directory folder, [Safe? safe]) async {
    final it = Files._(folder, safe);
    try { it._all.addAll(_read(await it._file.readAsString())); } catch (_) { /* nothing was kept, or it cannot be read */ }
    // (One that does not open may do so the next time. Until then nothing is written to it, or what is there would be lost.)
    if (safe != null) { try { final all = await safe.read(); if (all.isNotEmpty) it._secrets.addAll(_read(all)); await it._cleared(safe); it._opens = true; } catch (_) { it._secrets.removeWhere(_signedIn); /* nobody is, for now */ } }
    return it;
  }
  static Map<String, String> _read(String all) => (jsonDecode(all) as Map).cast();
  static bool _signedIn(String name, String _) => name.endsWith(':session') || name.endsWith(':visit');
  /// An iPhone's Keychain keeps what is in it when an app is deleted, and whoever installs it again is not signed in as whoever had it before. The file went
  /// with the app: where it does not say that this was done, it is done now. The key of the node stays, and the origin knows the device by it.
  Future<void> _cleared(Safe safe) async {
    if (_all.containsKey('cleared')) return;
    final had = _secrets.length; _secrets.removeWhere(_signedIn);
    if (_secrets.length < had) await safe.write(jsonEncode(_secrets));
    // (Nobody signs in before that is written down.)
    await keep('cleared', 'yes');
  }
  final File _file; final Safe? _safe; bool _opens = false;
  final _all = <String, String>{}, _secrets = <String, String>{};
  Future<void> _written = Future.value(), _shut = Future.value();
  bool _isSecret(String name) => _safe != null && (_signedIn(name, '') || name.startsWith('node:'));
  final _http = HttpClient()..connectionTimeout = const Duration(seconds: 10)..idleTimeout = const Duration(seconds: 60);

  @override String recall(String name) => (_isSecret(name) ? _secrets : _all)[name] ?? '';
  @override Future<String?> secret(String name, String Function() makes) async => _safe != null && !_opens ? null : await super.secret(name, makes);
  @override Future<void> keep(String name, String value) {
    final its = _isSecret(name) ? _secrets : _all;
    if (value.isEmpty) { its.remove(name); } else { its[name] = value; }
    if (its == _secrets) { final all = jsonEncode(_secrets); return _shut = _shut.then((_) async { try { if (_opens) await _safe!.write(all); } catch (_) { /* not kept */ } }); }
    final all = jsonEncode(_all);
    // Beside it first: whoever ends the app meanwhile finds the one or the other, and not half of it.
    return _written = _written.then((_) async {
      try { await _file.parent.create(recursive: true); await (await File('${_file.path}.new').writeAsString(all, flush: true)).rename(_file.path); } catch (_) { /* not kept */ }
    });
  }

  @override Future<Heard> ask(String method, Uri to, Map<String, String> headers, String? body, {Over? over}) async {
    final request = await _http.openUrl(method, to);
    if (over?.isOver ?? false) { request.abort(); throw const HttpException('given up'); }
    over?.then(request.abort);
    request.followRedirects = false;
    headers.forEach(request.headers.set);
    if (body != null) request.add(utf8.encode(body));
    final answer = await request.close(), said = <String, String>{};
    answer.headers.forEach((name, all) => said[name] = all.join(', '));
    return Heard(answer.statusCode, said, await answer.transform(const Utf8Decoder(allowMalformed: true)).join());
  }

  @override Stream<String> hear(Uri to, Map<String, String> headers) async* {
    final line = await WebSocket.connect('$to', headers: headers)..pingInterval = const Duration(seconds: 20);
    try { await for (final said in line) { if (said is String) yield said; } } finally { unawaited(line.close().catchError((_) {})); }
  }
}
