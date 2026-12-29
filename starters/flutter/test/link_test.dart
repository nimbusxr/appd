// Where a link leads in an app that is closed and in one that is open, and where the way back leads, as far down the page as somebody was: flutter test, in starters/flutter. The library
// is a server in this program, and the phone is made up.
import 'dart:convert';
import 'dart:io';

import 'package:appd_ui/appd_ui.dart';
import 'package:flutter/services.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

/// Each screen says where it is. There are two ways in: the beginning, and the loans.
Object screen(String at) => {
  'shell': {'kind': 'desk', 'brand': 'Library', 'home': 'home'}, 'nav': [{'label': 'Books', 'to': 'home', 'screen': 'home'}, {'label': 'Loans', 'to': 'loans', 'screen': 'loans'}],
  'screen': {'name': at.split('/').first, 'title': at}, 'panels': [{'from': 'main/books', 'id': 'said', 'version': at, 'blocks': [{'blocks': [{'column': {'children': [{'text': {'value': 'at $at'}}, {'style': {'height': 1500}, 'text': {'value': 'A long page'}}]}}]}]}],
};

void main() {
  late HttpServer library; late String desk; late Directory folder;
  Future<void> waits(WidgetTester on, String text) async {
    for (var i = 0; i < 200; i++) {
      await on.runAsync(() => Future<void>.delayed(const Duration(milliseconds: 5))); await on.pump(const Duration(milliseconds: 5));
      if (find.text(text, findRichText: true).evaluate().isNotEmpty) return;
    }
    fail('"$text" is not there, but ${find.byType(RichText).evaluate().map((one) => (one.widget as RichText).text.toPlainText())}');
  }
  /// The app, opened with a link or without one, by whoever has it (`development`: by whoever makes it).
  Future<void> opens(WidgetTester on, {String? link, bool development = false}) async {
    await on.runAsync(() async {
      HttpOverrides.global = null; folder = await Directory.systemTemp.createTemp('appd');
      library = await HttpServer.bind(InternetAddress.loopbackIPv4, 0); desk = 'http://127.0.0.1:${library.port}/library/main/desk';
      library.listen((asked) {
        final at = asked.uri.pathSegments.skip(3).join('/'), here = asked.uri.path.startsWith('/library/main/desk');
        asked.response..statusCode = here ? 200 : 404..headers.set('x-appd', '1')..write(jsonEncode(here ? screen(at.isEmpty ? 'home' : at) : {}))..close();
      });
    });
    final phone = on.binding.defaultBinaryMessenger;
    phone.setMockMethodCallHandler(const MethodChannel('appd/phone'), (_) async => {'folder': folder.path, 'says': 'Library', 'id': 'example.library', 'development': development ? 'yes' : ''});
    phone.setMockMethodCallHandler(const MethodChannel('appd/safe'), (_) async => '');
    if (link != null) { on.platformDispatcher.defaultRouteNameTestValue = link.replaceAll('DESK', desk); addTearDown(on.platformDispatcher.clearDefaultRouteNameTestValue); }
    await on.pumpWidget(AppdScreens(at: desk));
  }
  Future<void> follows(WidgetTester on, String link) => on.binding.defaultBinaryMessenger.handlePlatformMessage('flutter/navigation',
    const JSONMethodCodec().encodeMethodCall(MethodCall('pushRouteInformation', {'location': link.replaceAll('DESK', desk), 'state': null})), (_) {});
  Finder back() => find.bySemanticsLabel('Back');
  Future<void> closes(WidgetTester on) async { await on.pumpWidget(const SizedBox()); await on.pump(const Duration(minutes: 2)); await on.runAsync(() async { await library.close(force: true); await folder.delete(recursive: true); }); }

  testWidgets('a link opens its screen in an app that was closed, and the way back leads to where the app begins', (on) async {
    await opens(on, link: 'library://open?at=DESK/book/42'); await waits(on, 'at book/42');
    await on.tap(back()); await waits(on, 'at home'); expect(back(), findsNothing);
    await closes(on);
  });
  testWidgets('a finger from the side of an iPhone goes back, and one from the middle does not', (on) async {
    await opens(on, link: 'library://open?at=DESK/book/42'); await waits(on, 'at book/42');
    await on.dragFrom(const Offset(200, 300), const Offset(200, 0)); await on.pump(); expect(back(), findsOneWidget);
    await on.dragFrom(const Offset(5, 300), const Offset(30, 0)); await on.pump(); expect(back(), findsOneWidget);
    await on.dragFrom(const Offset(5, 300), const Offset(200, 0)); await waits(on, 'at home'); expect(back(), findsNothing);
    await closes(on);
  }, variant: TargetPlatformVariant.only(TargetPlatform.iOS));
  testWidgets('a link opens its screen in an app that is open, and the way back leads to where somebody was', (on) async {
    await opens(on); await waits(on, 'at home');
    await follows(on, 'library://open?at=DESK/shelf/7'); await waits(on, 'at shelf/7');
    await follows(on, 'DESK/book/42'); await waits(on, 'at book/42');
    await on.tap(back()); await waits(on, 'at shelf/7');
    // One of the ways in starts over from there.
    await follows(on, 'library://open?at=DESK/loans'); await waits(on, 'at loans'); expect(back(), findsNothing);
    await closes(on);
  });
  testWidgets('whoever comes back to an app that the phone had ended is where they were, and its first link is not opened once more', (on) async {
    for (final development in [false, true]) {
      await opens(on, link: 'library://open?at=DESK/book/42', development: development); await waits(on, 'at book/42');
      await follows(on, 'library://open?as=released&at=DESK/shelf/7'); await waits(on, 'at shelf/7');
      await on.restartAndRestore(); await waits(on, 'at shelf/7');
      await on.tap(back()); await waits(on, 'at book/42');
      await on.restartAndRestore(); await waits(on, 'at book/42');
      if (!development) { await on.tap(back()); await waits(on, 'at home'); }
      expect(back(), findsNothing);
      await closes(on);
    }
  });
  testWidgets('whoever comes back is as far down the page as they were, and another page begins at its top', (on) async {
    await opens(on); await waits(on, 'at home'); double far() => on.state<ScrollableState>(find.byType(Scrollable).first).position.pixels;
    await on.drag(find.text('A long page', findRichText: true), const Offset(0, -320)); await on.pumpAndSettle(); final was = far(); expect(was, greaterThan(250));
    await follows(on, 'DESK/book/42'); await waits(on, 'at book/42'); expect(far(), 0);
    await on.tap(back()); await waits(on, 'at home'); expect(far(), was);
    await closes(on);
  });
  testWidgets('a link to what is not shown here leads nowhere, and says so', (on) async {
    await opens(on, link: 'library://open?at=https://elsewhere.example/library/main/desk/book/42'); await waits(on, "That is not a screen's address"); await waits(on, 'at home');
    await closes(on);
  });
  testWidgets('for whoever makes the app a link opens whatever is there, and that is where it begins', (on) async {
    await opens(on, link: 'library://open?at=DESK/book/42', development: true); await waits(on, 'at book/42'); expect(back(), findsNothing);
    await follows(on, 'library://open?as=released&at=DESK/shelf/7'); await waits(on, 'at shelf/7');
    await on.tap(back()); await waits(on, 'at book/42');
    await closes(on);
  });
}
