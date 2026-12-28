// Long lists, of which only what is in sight is drawn: flutter test, in sdk/dart/blocks.
import 'package:appd/appd.dart';
import 'package:appd_blocks/appd_blocks.dart';
import 'package:flutter/material.dart' hide Theme;
import 'package:flutter_test/flutter_test.dart';

Map<String, Object?> row(int n, [double height = 60]) => {'key': 'book-$n', 'style': {'height': height}, 'text': {'value': 'Book $n'}};

void main() {
  // The page shows 600 of what is in it, below as much as is said to be before the list.
  final way = ScrollController();
  Widget page(List<Map<String, Object?>> blocks) => MaterialApp(home: SingleChildScrollView(controller: way, child: Blocks(Json(blocks), panel: null, app: null)));
  Future<void> shows(WidgetTester tester, List<Map<String, Object?>> blocks) async { await tester.pumpWidget(page(blocks)); await tester.pump(); await tester.pump(); if (way.offset != 0) way.jumpTo(0); await tester.pump(); }
  Finder book(int n) => find.text('Book $n', findRichText: true);
  int drawn(WidgetTester tester, int count) => [for (var n = 0; n < count; n++) n].where((n) => book(n).evaluate().isNotEmpty).length;
  double top(WidgetTester tester, int n) => tester.getTopLeft(book(n)).dy;
  final before = {'text': {'value': 'Before'}, 'style': {'height': 100.0}}, after = {'text': {'value': 'After'}, 'style': {'height': 40.0}};

  for (final (name, list) in <(String, Map<String, Object?> Function(List<Map<String, Object?>>))>[
    ('a list', (rows) => {'style': {'gap': 10}, 'scroll': {'children': rows}}),
    ('a column', (rows) => {'style': {'gap': 10, 'padding': 0}, 'column': {'children': rows}}),
    ('a table', (rows) => {'style': {'gap': 10}, 'table': {'columns': [<String, Object?>{}], 'rows': [for (final one in rows) {'key': one['key'], 'row': {'children': [{...one}..remove('key')]}}]}}),
    ('a grid', (rows) => {'style': {'gap': 10}, 'grid': {'columns': 1, 'children': rows}}),
  ]) {
    testWidgets('$name of 1000 draws what is in sight and near it, and is as long as all of them', (tester) async {
      await shows(tester, [before, list([for (var n = 0; n < 1000; n++) row(n)]), after]);
      expect(way.position.maxScrollExtent, 100 + 1000 * 70 - 10 + 40 - 600);
      expect(drawn(tester, 1000), lessThan(25)); expect(top(tester, 0), 100); expect(book(7), findsOneWidget);
      way.jumpTo(35000); await tester.pump();
      // (It is drawn in the frame in which it comes into sight.)
      expect(top(tester, 500), 100 + 500 * 70 - 35000); expect(book(506), findsOneWidget); expect(book(0), findsNothing); expect(drawn(tester, 1000), lessThan(25));
      way.jumpTo(way.position.maxScrollExtent); await tester.pump(); await tester.pump();
      expect(top(tester, 999), 600 - 40 - 60); expect(find.text('After', findRichText: true), findsOneWidget);
    });
  }

  testWidgets('a grid has as many beside each other as fit', (tester) async {
    await shows(tester, [{'style': {'gap': 10}, 'grid': {'minColumn': 150, 'children': [for (var n = 0; n < 100; n++) row(n)]}}]);
    // 800 wide: five of them, with four gaps.
    expect(way.position.maxScrollExtent, 20 * 70 - 10 - 600); expect(top(tester, 4), 0); expect(top(tester, 5), 70); expect(tester.getTopLeft(book(6)).dx, 162);
  });
  testWidgets('what is in sight stays where it is when those above it turn out to be taller', (tester) async {
    double high(int n) => n < 30 ? 60 : 90;
    await shows(tester, [{'scroll': {'children': [for (var n = 0; n < 200; n++) row(n, high(n))]}}]);
    way.jumpTo(9000); await tester.pump(); await tester.pump();
    final n = [for (var n = 0; n < 200; n++) n].firstWhere((n) => book(n).evaluate().isNotEmpty && top(tester, n) >= 0);
    for (var up = 0; up < 60; up++) {
      final was = top(tester, n), at = way.offset; if (at < 100 || book(n).evaluate().isEmpty) break;
      way.jumpTo(at - 5); await tester.pump(); expect(top(tester, n), was + 5);
    }
    // And at the top it is the first.
    for (var up = 0; up < 400 && way.offset > 0; up++) { way.jumpTo(way.offset < 50 ? 0 : way.offset - 50); await tester.pump(); }
    expect(top(tester, 0), 0);
  });
  testWidgets('a finger that throws it sees no hole, whichever way', (tester) async {
    await shows(tester, [{'scroll': {'children': [for (var n = 0; n < 400; n++) row(n, 40.0 + n * 7 % 50)]}}]);
    for (final by in [-400.0, -400.0, 400.0]) {
      await tester.fling(find.byType(SingleChildScrollView).first, Offset(0, by), 6000);
      for (var frame = 0; frame < 120; frame++) {
        await tester.pump(const Duration(milliseconds: 16));
        final here = [for (var n = 0; n < 400; n++) if (book(n).evaluate().isNotEmpty) (top(tester, n), 40.0 + n * 7 % 50)];
        expect(here.first.$1, lessThanOrEqualTo(0)); expect(here.last.$1 + here.last.$2, greaterThanOrEqualTo(600));
        for (var at = 1; at < here.length; at++) { expect(here[at].$1, closeTo(here[at - 1].$1 + here[at - 1].$2, 0.01)); }
      }
    }
  });
  testWidgets('what is said of one of them later is there, and one that comes or goes', (tester) async {
    List<Map<String, Object?>> list(List<Map<String, Object?>> rows) => [{'scroll': {'children': rows}}];
    final all = [for (var n = 0; n < 100; n++) row(n)]; await shows(tester, list(all));
    await tester.pumpWidget(page(list([{...row(0), 'text': {'value': 'Emma'}}, ...all.skip(1)]))); expect(find.text('Emma', findRichText: true), findsOneWidget);
    await tester.pumpWidget(page(list([...all.take(2), row(777), ...all.skip(2)]))); expect(top(tester, 777), 120); expect(top(tester, 2), 180);
    await tester.pumpWidget(page(list([...all.skip(1)]))); expect(top(tester, 1), 0); expect(way.position.maxScrollExtent, 99 * 60 - 600);
    // One that is not there takes no room, whether it is in sight or not.
    await tester.pumpWidget(page(list([for (final one in all) one['key'] == 'book-1' ? {...one, 'show': {r'$value': 'no', 'equals': true}} : one]))); expect(top(tester, 2), 60);
    await tester.pumpWidget(page(list(all.take(3).toList()))); await tester.pump(); expect(top(tester, 2), 120); expect(book(3), findsNothing);
  });
  testWidgets('a heading among many stays at the upper edge while they are in sight', (tester) async {
    await shows(tester, [{'column': {'children': [for (var n = 0; n < 200; n++) {...row(n), if (n % 50 == 0) 'sticky': true}]}}]);
    way.jumpTo(60.0 * 80); await tester.pump(); expect(top(tester, 50), 0); expect(book(40), findsNothing);
  });
}
