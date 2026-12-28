// The node an app carries: what it is started with, and what an app says to it. The library itself is made up here.
import 'dart:convert';
import 'dart:io';

import 'package:appd/appd.dart';
import 'package:test/test.dart';

import 'made.dart';

const at = 'https://library.example/app/main/desk';

/// A safe that does not open, or one with something in it.
class Locked implements Safe {
  Locked([this.all]); String? all;
  @override Future<String> read() async => all ?? (throw StateError('it does not open'));
  @override Future<void> write(String all) async => this.all = all;
}

/// One that is read, and into which nothing goes.
class Full extends Locked {
  Full(super.all);
  @override Future<void> write(String all) async => throw StateError('it keeps nothing');
}

void main() {
  test('it is started for the application and where it is from, and has the same key the next time', () async {
    final device = Made(), told = <Map<String, Object?>>[];
    Future<int> library(String config) async { told.add((jsonDecode(config) as Map).cast()); return 49152; }
    final node = (await Node.start(library, at, device: device, folder: '/its/own', says: 'Library for iOS 1.0'))!;
    await Node.start(library, at, device: device, folder: '/its/own');
    expect(node.origin, 'http://127.0.0.1:49152'); expect(node.name, 'app-library-example');
    expect({...told.first}..remove('key')..remove('word'), {'node': 'app-library-example', 'origin': 'https://library.example', 'app': 'app', 'data': '/its/own', 'says': 'Library for iOS 1.0'});
    expect(base64Decode(told.first['key'] as String), hasLength(32)); expect(told.last['key'], told.first['key']);
    expect(base64Decode(told.first['word'] as String), hasLength(32)); expect(told.first['word'], isNot(told.first['key']));
    expect(device.kept.values, isNot(contains(told.first['word'])));
  });
  test('there is none where the library does not start, where a node is named already, and where its key cannot be kept', () async {
    var asked = 0; Future<int> library(String config) async { asked++; return -1; }
    expect(await Node.start(library, at, device: Made(), folder: '/'), isNull); expect(asked, 1);
    expect(await Node.start(library, 'https://library.example/@desk-1/app/main/desk', device: Made(), folder: '/'), isNull);
    final folder = await Directory.systemTemp.createTemp('appd'); addTearDown(() => folder.delete(recursive: true));
    expect(await Node.start(library, at, device: await Files.open(folder, Locked()), folder: '/'), isNull); expect(asked, 1);
  });
  test('the app asks its node, says its word with every request, and shows no address of it', () async {
    final device = Made(), node = await Node.start((_) async => 49152, at, device: device, folder: '/'), app = AppdApp(at, device: device, node: node), home = app.screen(app.home);
    addTearDown(app.close); home.listen(() {}); await soon();
    expect(device.all, isNotEmpty);
    for (final it in device.all) { expect(it.to.origin, 'http://127.0.0.1:49152'); expect(it.headers['x-appd-word'], node!.word); }
    expect(device.all.last.to.path, startsWith('/@app-library-example/app/main/desk'));
    expect(app.place(Uri.parse('https://library.example/app/main/desk/book/42')), Place('book/42'));
  });
  test('what is secret is in the safe, and in no file', () async {
    final folder = await Directory.systemTemp.createTemp('appd'), safe = Locked(''); addTearDown(() => folder.delete(recursive: true));
    final device = await Files.open(folder, safe); await device.keep('desk:session', 'who-this-is'); await device.keep('shell', 'seen by anybody');
    expect(File('${folder.path}/appd.json').readAsStringSync(), isNot(contains('who-this-is'))); expect(safe.all, contains('who-this-is'));
    final again = await Files.open(folder, safe); expect(again.recall('desk:session'), 'who-this-is'); expect(again.recall('shell'), 'seen by anybody');
  });
  test('whoever installs a deleted app again is not signed in as whoever had it, and it is the same device', () async {
    final folder = await Directory.systemTemp.createTemp('appd'), safe = Locked(jsonEncode({'desk:session': 'who-had-it', 'node:app': 'its key'})); addTearDown(() => folder.delete(recursive: true));
    final device = await Files.open(folder, safe); expect(device.recall('desk:session'), ''); expect(device.recall('node:app'), 'its key');
    expect(jsonDecode(safe.all!), {'node:app': 'its key'});
    await device.keep('desk:session', 'who-has-it'); await device.keep('shell', 'kept');
    expect((await Files.open(folder, safe)).recall('desk:session'), 'who-has-it');
  });
  test('where the safe does not open, or keeps nothing, the first time, nobody is signed in, and it is tried again the next time', () async {
    for (final first in [Locked(), Full(jsonEncode({'desk:session': 'who-had-it'}))]) {
      final folder = await Directory.systemTemp.createTemp('appd'); addTearDown(() => folder.delete(recursive: true));
      final device = await Files.open(folder, first); expect(device.recall('desk:session'), ''); await device.keep('shell', 'kept');
      expect((await Files.open(folder, Locked(jsonEncode({'desk:session': 'who-had-it'})))).recall('desk:session'), '');
    }
  });
}
