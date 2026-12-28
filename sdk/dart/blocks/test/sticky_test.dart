// Headings that stay while somebody scrolls: flutter test, in sdk/dart/blocks.
import 'package:appd/appd.dart';
import 'package:appd_blocks/appd_blocks.dart';
import 'package:flutter/material.dart' hide Theme;
import 'package:flutter_test/flutter_test.dart';

Map<String, Object?> text(String value, [double height = 100]) => {'text': {'value': value}, 'style': {'height': height}};

void main() {
  // The page begins below a bar that is 50 high, and shows 550 of what is in it.
  Future<ScrollController> shows(WidgetTester tester, List<Map<String, Object?>> blocks) async {
    final way = ScrollController(); addTearDown(way.dispose);
    await tester.pumpWidget(MaterialApp(home: Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: [const SizedBox(height: 50), Expanded(child: SingleChildScrollView(controller: way, child: Blocks(Json(blocks), panel: null, app: null)))])));
    await tester.pump();
    return way;
  }
  double at(WidgetTester tester, String words) => tester.getTopLeft(find.text(words, findRichText: true)).dy;

  testWidgets('it goes along until it is at the upper edge, stays there, and goes with the last of what it is in', (tester) async {
    final way = await shows(tester, [text('Before', 200), {'column': {'children': [{...text('A to C', 40), 'sticky': true, 'style': {'height': 40, 'top': 8}}, for (var i = 0; i < 10; i++) text('Book $i')]}}, text('After', 900)]);
    expect(at(tester, 'A to C'), 250);
    way.jumpTo(100); await tester.pump(); expect(at(tester, 'A to C'), 150);
    way.jumpTo(700); await tester.pump(); expect(at(tester, 'A to C'), 58); expect(at(tester, 'Book 5'), 90);
    // It is as far down in the column as it goes: 200 + 40 + 1000 - 40, less what was scrolled.
    way.jumpTo(1230); await tester.pump(); expect(at(tester, 'A to C'), 50 + 1200 - 1230);
  });
  testWidgets('a finger finds it where it is seen, and not what is under it', (tester) async {
    final way = await shows(tester, [{'column': {'children': [
      {'sticky': true, 'press': {'put': {'open': true}}, 'text': {'value': 'All of them'}, 'style': {'height': 40}}, {'show': {r'$value': 'open', 'equals': true}, ...text('It is open', 20)}, for (var i = 0; i < 20; i++) text('Book $i')]}}]);
    way.jumpTo(500); await tester.pump(); expect(at(tester, 'All of them'), 50);
    await tester.tapAt(const Offset(20, 70)); await tester.pump(const Duration(seconds: 1));
    expect(find.text('It is open', findRichText: true), findsOneWidget);
  });
  testWidgets('the names of the columns of a table stay as long as there are rows', (tester) async {
    Map<String, Object?> row(String title, String by) => {'row': {'children': [text(title, 40), text(by, 40)]}};
    final way = await shows(tester, [{'table': {'columns': [{}, {}], 'header': true, 'rows': [row('Title', 'Author'), for (var i = 0; i < 40; i++) row('Book $i', 'Somebody')]}}, text('After', 900)]);
    way.jumpTo(600); await tester.pump(); expect(at(tester, 'Title'), 50); expect(at(tester, 'Author'), 50);
    way.jumpTo(1700); await tester.pump(); expect(at(tester, 'Title'), lessThan(50));
  });
}
