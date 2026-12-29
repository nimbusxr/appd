// What somebody looks at stays where it is when a panel comes late: by the cases that React Native goes through too, and on a page. flutter test, in sdk/dart/blocks.
import 'dart:convert';
import 'dart:io';

import 'package:appd/appd.dart';
import 'package:appd_blocks/appd_blocks.dart';
import 'package:appd_blocks/src/stays.dart';
import 'package:flutter/material.dart' hide Theme;
import 'package:flutter_test/flutter_test.dart';

/// A device whose application has these panels, each 100 high, but for a list of many.
class _Made extends Device {
  List<String> panels = [];
  Object? _blocks(String name) => name == 'list'
    ? [{'scroll': {'children': [for (var n = 0; n < 100; n++) {'key': 'row-$n', 'style': {'height': n < 30 ? 60 : 90}, 'text': {'value': 'Row $n'}}]}}]
    : [{'style': {'height': 100}, 'text': {'value': name}}];
  @override String recall(String name) => '';
  @override void keep(String name, String value) {}
  @override Stream<String> hear(Uri to, Map<String, String> headers) => Stream.error(StateError('no line'));
  @override Future<Heard> ask(String method, Uri to, Map<String, String> headers, String? body, {Over? over}) async => Heard(200, {'x-appd': '1'}, jsonEncode({
    'shell': {'kind': 'desk', 'brand': 'Library', 'home': 'home'}, 'nav': [], 'screen': {'name': 'home', 'title': 'Home', 'gap': 10, 'padding': 0},
    'panels': [for (final name in panels) {'from': 'main/$name', 'id': name, 'version': '1', 'blocks': [{'blocks': _blocks(name)}]}],
  }));
}

void main() {
  (double, double) two(Json it) => (it.list[0].number!, it.list[1].number!);
  Map<String, Stand> all(Json it) => {for (final one in (it.value! as Map).entries) one.key as String: two(Json(one.value))};
  for (final one in Json.of(File('../../schemas/stays.json').readAsStringSync())['cases'].list) {
    test(one['name'].text, () => expect(stays(all(one['was']), all(one['now']), one['top'].number!, one['room'].number!, one['gone'].list.map(two).toList()), one['by'].number));
  }

  // The page shows 600 of what is in it, under something else that is 50 high.
  Future<(Future<void> Function(List<String>), ScrollController, Future<void> Function())> opens(WidgetTester tester, List<String> panels) async {
    final device = _Made()..panels = panels, app = AppdApp('https://library.example/app/main/desk', device: device), screen = app.screen(app.home), way = ScrollController();
    await tester.pumpWidget(MaterialApp(home: SingleChildScrollView(controller: way, child: Column(children: [const SizedBox(height: 50), BlockScreen(screen, app)]))));
    await tester.pump(); await tester.pump();
    return ((List<String> now) async { device.panels = now; await tester.runAsync(screen.refresh); await tester.pump(); }, way, () async { app.close(); await tester.pumpWidget(const SizedBox()); await tester.pump(const Duration(minutes: 1)); });
  }
  double top(WidgetTester tester, String name) => tester.getTopLeft(find.text(name, findRichText: true)).dy;

  testWidgets('what is in view stays in the very frame in which more comes above it, and between two in view the lower one', (tester) async {
    final names = [for (var n = 0; n < 20; n++) 'p$n']; final (shows, way, ends) = await opens(tester, names);
    // (At the top of the page what is new is seen.)
    await shows(['first', ...names]); expect((way.offset, top(tester, 'first')), (0, 50));
    way.jumpTo(600); await tester.pump(); final was = top(tester, 'p7');
    await shows(['late', 'first', ...names]); expect((top(tester, 'p7'), way.offset), (was, 710));
    await shows(['late', 'first', ...names.sublist(0, 7), 'more', ...names.sublist(7)]); expect((top(tester, 'p7'), way.offset), (was, 820)); expect(top(tester, 'more'), was - 110);
    await shows(names); expect((top(tester, 'p7'), way.offset), (was, 490));
    await ends();
  });

  testWidgets('a list above that turns out to be longer has seen to that by itself, and it is not done twice', (tester) async {
    final (shows, way, ends) = await opens(tester, ['list', 'p1', 'p2', 'p3', 'p4', 'p5', 'p6', 'p7']); double end() => way.position.maxScrollExtent;
    // Its last rows are drawn for the first time when somebody comes there, and are half as high again as the first ones. (p5 begins 320 before the end of the page.)
    final long = end(); way.jumpTo(long - 100);
    for (var frame = 0; frame < 4; frame++) { await tester.pump(); expect(top(tester, 'p5'), 600 + 100 - 320); }
    expect(end(), greaterThan(long));
    await shows(['late', 'list', 'p1', 'p2', 'p3', 'p4', 'p5', 'p6', 'p7']); expect(top(tester, 'p5'), 600 + 100 - 320);
    await ends();
  });
}
