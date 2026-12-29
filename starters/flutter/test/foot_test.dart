// What the app says of the connection comes over the foot of the page by itself: flutter test, in starters/flutter.
import 'dart:convert';
import 'dart:io';

import 'package:appd_blocks/appd_blocks.dart' show BlockPanels;
import 'package:appd_ui/appd_ui.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  testWidgets('a finger that was on its way when the connection went presses what was there, and nothing is covered for good', (tester) async {
    HttpOverrides.global = null;
    tester.view..physicalSize = const Size(400, 700)..devicePixelRatio = 1;
    final folder = Directory.systemTemp.createTempSync('appd-foot'); var down = false, lent = 0;
    // (More books than there is room for.)
    Map<String, Object?> book(int i) => {'press': {'label': 'Lend $i', 'method': 'POST', 'path': '/loans', 'body': {'book': i}}, 'text': {'value': 'Lend $i'}, 'style': {'height': 60}};
    final desk = {'shell': {'kind': 'desk', 'brand': 'Library', 'home': 'home', 'version': '1'}, 'nav': [], 'screen': {'name': 'home', 'title': 'Home'}, 'panels': [{'from': 'main/books', 'id': 'books', 'version': '1', 'blocks': [{'blocks': [for (var i = 1; i <= 11; i++) book(i)]}]}]};
    late HttpServer origin;
    await tester.runAsync(() async {
      origin = await HttpServer.bind('127.0.0.1', 0);
      origin.listen((asked) async {
        await asked.drain<void>();
        final to = asked.uri.path, last = asked.uri.pathSegments.last;
        final says = to.contains('/_edge/nodes/') ? {'link': down ? 'down' : 'up', 'behind': false, 'components': [], 'outbox': {'pending': 0}} : last == 'desk' ? desk : last == 'loans' ? {'lent': ++lent} : {};
        asked.response..statusCode = last == '_watch' ? 404 : 200..headers.set('x-appd', '1')..headers.contentType = ContentType.json;
        if (down) asked.response.headers.set('x-appd-offline', '1');
        asked.response.write(jsonEncode(says)); await asked.response.close();
      });
    });
    final calls = tester.binding.defaultBinaryMessenger;
    calls.setMockMethodCallHandler(const MethodChannel('appd/phone'), (call) async => call.method == 'about' ? {'folder': folder.path, 'says': 'Library', 'id': 'example.library', 'development': 'yes'} : null);
    calls.setMockMethodCallHandler(const MethodChannel('appd/safe'), (call) async => '');
    Future<void> until(bool Function() is_) async {
      for (var i = 0; i < 400 && !is_(); i++) { await tester.runAsync(() => Future<void>.delayed(const Duration(milliseconds: 5))); await tester.pump(const Duration(milliseconds: 20)); }
      expect(is_(), true);
    }
    // What is under way has time to be asked, answered and shown.
    Future<void> settles() async { var rounds = 0; await until(() => ++rounds > 60); }
    // (Another, which nobody sees, keeps as much room for it at the end of the page.)
    final bar = find.textContaining('Offline.').last;

    await tester.pumpWidget(AppdScreens(at: 'http://127.0.0.1:${origin.port}/@phone/app/main/desk'));
    await until(() => find.text('Lend 1').evaluate().isNotEmpty);
    // A point just above the lower edge, and whichever book is there.
    const at = Offset(200, 690);
    down = true;
    await until(() => find.textContaining('Offline.').evaluate().isNotEmpty);
    expect(tester.getRect(bar).top, lessThan(690));
    await tester.tapAt(at); await until(() => lent == 1); await settles();
    // It has been there for a while: whoever presses it now presses it, and nothing under it.
    await tester.tapAt(at); await settles();
    expect(lent, 1);
    // All of the page can be scrolled out from under it.
    await tester.drag(find.text('Lend 5'), const Offset(0, -600)); await settles();
    expect(tester.getRect(find.byType(BlockPanels)).bottom, lessThanOrEqualTo(tester.getRect(bar).top));

    await tester.pumpWidget(const SizedBox()); await tester.pump(const Duration(minutes: 1));
    await tester.runAsync(() => origin.close(force: true)); folder.deleteSync(recursive: true); tester.view.reset();
  });
}
