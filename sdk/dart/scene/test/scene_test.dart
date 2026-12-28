// What a finger does to a scene, what its view is told, and where what stands in it is: flutter test, in sdk/dart/scene.
import 'package:appd/appd.dart' show Json;
import 'package:appd_blocks/appd_blocks.dart';
import 'package:appd_scene/appd_scene.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter/material.dart' hide Theme;
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';

/// A room with one shelf, which has a name, in a page that is longer than the screen.
Map<String, Object?> page(num high) => {'column': {'children': [
  {'on': {'pressed': {'put': {'open': true}}}, 'style': {'height': 300}, 'fallback': {'text': {'value': 'No room here'}}, 'piece': {'name': 'scene', 'says': {'name': 'shelf', 'chosen': 'danger', 'things': [
    {'box': {'size': [1, high, 1]}, 'key': 'novels', 'label': 'Novels', 'color': 'accent'}, {'at': [0, high, 0], 'block': {'text': {'value': 'Your book'}}}]}}},
  {'show': {r'$value': 'open', 'equals': true}, 'text': {'value': 'It is open'}},
  {'style': {'height': 2000}, 'text': {'value': 'Below'}}]}};

void main() {
  final told = <MethodCall>[]; late int id; final page_ = ScrollController();
  Future<void> shows(WidgetTester tester, [num high = 2]) async {
    await tester.pumpWidget(MaterialApp(home: SingleChildScrollView(controller: page_, child: Blocks(Json([page(high)]), panel: null, app: null, pieces: {'scene': (_, piece) => SolidScene(piece)}))));
    await tester.pump();
  }
  /// The view says something.
  Future<void> says(WidgetTester tester, String what, Object? it) async {
    await tester.binding.defaultBinaryMessenger.handlePlatformMessage('appd/scene/$id', const StandardMethodCodec().encodeMethodCall(MethodCall(what, it)), (_) {});
    await tester.pump();
  }
  setUp(() {
    debugDefaultTargetPlatformOverride = TargetPlatform.iOS; told.clear();
    final all = TestDefaultBinaryMessengerBinding.instance.defaultBinaryMessenger;
    all.setMockMethodCallHandler(SystemChannels.platform_views, (it) async {
      if (it.method != 'create') return null;
      id = (it.arguments as Map)['id'] as int; told.add(MethodCall('create', const StandardMessageCodec().decodeMessage(ByteData.sublistView((it.arguments as Map)['params'] as Uint8List))));
      all.setMockMethodCallHandler(MethodChannel('appd/scene/$id'), (it) async { told.add(it); return null; });
      return null;
    });
  });
  // (Each test ends as it began, or Flutter says that something was left behind.)
  void scene(String name, Future<void> Function(WidgetTester tester) does) => testWidgets(name, (tester) async { try { await shows(tester); await does(tester); } finally { debugDefaultTargetPlatformOverride = null; } });

  scene('one finger that begins sideways turns it, and the page stays', (tester) async {
    final finger = await tester.startGesture(const Offset(200, 150)); await finger.moveBy(const Offset(30, 5)); await finger.moveBy(const Offset(10, 5)); await finger.up();
    expect(told.last.method, 'goes'); expect(told.last.arguments, [-4, 2, 1, 1]); expect(page_.offset, 0);
  });
  scene('one finger that begins up scrolls the page, and it stays', (tester) async {
    await tester.dragFrom(const Offset(200, 250), const Offset(5, -100)); await tester.pump();
    expect(told.where((it) => it.method == 'goes'), isEmpty); expect(page_.offset, greaterThan(50));
  });
  scene('two fingers come closer', (tester) async {
    final a = await tester.startGesture(const Offset(150, 150)), b = await tester.startGesture(const Offset(250, 150)); await b.moveBy(const Offset(100, 0));
    expect(told.last.arguments, [-20, 0, 2, 1]); await a.up(); await b.up();
  });
  scene('a finger that only touches it presses', (tester) async {
    await tester.tapAt(const Offset(200, 150)); expect(told.last.method, 'presses'); expect(told.last.arguments, [200, 150]);
    await says(tester, 'pressed', 'novels'); expect(find.text('It is open'), findsOneWidget);
    final now = told.last.arguments as Map; expect(now['chosen'], 'novels'); expect(now.containsKey('scene'), isFalse);
  });
  scene('what stands in it is where the view says, and is heard there', (tester) async {
    final hears = tester.ensureSemantics();
    await says(tester, 'moved', Float64List.fromList([0, 100, 120, 5, 1, 1, 100, 80, 5, 1])); await tester.pump();
    expect(tester.getSemantics(find.bySemanticsLabel('Novels')), containsSemantics(isButton: true, hasTapAction: true)); expect(tester.getCenter(find.bySemanticsLabel('Novels')), const Offset(100, 120));
    final book = find.text('Your book'); expect(tester.getBottomLeft(book).dy, 80); expect(tester.getCenter(book).dx, closeTo(100, 0.1));
    await says(tester, 'moved', Float64List.fromList([0, 140, 120, 5, 1, 1, 140, 80, 5, 1])); expect(tester.getCenter(book).dx, closeTo(140, 0.1));
    tester.semantics.tap(find.semantics.byLabel('Novels')); await tester.pump(); expect(find.text('It is open'), findsOneWidget);
    hears.dispose();
  });
  scene('it is told everything once, and then only what is another', (tester) async {
    expect(told.map((it) => it.method), ['create']); expect((told.single.arguments as Map).keys, containsAll(['scene', 'chosen', 'still', 'colors']));
    await shows(tester); expect(told, hasLength(1));
    await shows(tester, 3); expect(told, hasLength(2)); expect((told.last.arguments as Map)['scene'], isNotNull);
  });
  scene('where it cannot be, its fallback is', (tester) async {
    await says(tester, 'cannot', null); expect(find.text('No room here'), findsOneWidget); expect(find.byType(SolidScene), findsNothing);
  });
}
