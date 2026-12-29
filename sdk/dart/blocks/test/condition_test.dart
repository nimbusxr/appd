// What a condition says of a value on the screen, by the cases that every SDK goes through that draws: flutter test, in sdk/dart/blocks.
import 'dart:async';
import 'dart:convert';
import 'dart:io';

import 'package:appd/appd.dart';
import 'package:appd_blocks/appd_blocks.dart';
import 'package:appd_blocks/src/block.dart';
import 'package:flutter/material.dart' hide Theme;
import 'package:flutter_test/flutter_test.dart';

/// A device whose desk has two panels on its first screen.
class Made extends Device {
  @override String recall(String name) => '';
  @override void keep(String name, String value) {}
  @override Stream<String> hear(Uri to, Map<String, String> headers) => Stream.error(StateError('no line'));
  @override Future<Heard> ask(String method, Uri to, Map<String, String> headers, String? body, {Over? over}) async => Heard(200, {'x-appd': '1'}, jsonEncode({
    'shell': {'kind': 'desk', 'brand': 'Library', 'home': 'home'}, 'nav': [], 'screen': {'name': 'home', 'title': 'Home'},
    'panels': [for (final name in ['loan', 'desk']) {'from': 'main/$name', 'id': name, 'version': '1', 'blocks': [{'text': name}]}],
  }));
}

void main() {
  test('how faint a block is while what was pressed on it is on its way', () {
    final all = Json.of(File('../../schemas/conditions.json').readAsStringSync())['sending'].list; expect(all.length, greaterThan(5));
    for (final one in all) {
      final block = Block.all([one['block']], const []).single, says = [block.json['style'], for (final (condition, style) in block.states) if (condition.state == Doing.sending) style];
      expect(says.map((it) => it['opacity'].number).nonNulls.lastOrNull, one['opacity'].number, reason: one['name'].text);
    }
  });
  for (final one in Json.of(File('../../schemas/conditions.json').readAsStringSync())['across'].list) {
    testWidgets('whose value that is: ${one['name'].text}', (tester) async {
      final app = AppdApp('https://library.example/app/main/desk', device: Made()), home = app.screen(app.home), sees = [for (final it in one['sees'].list) it.list], late = one['late'].text;
      final ends = home.listen(() {}); await tester.pump(const Duration(milliseconds: 5));
      Panel panel(String name) => home.view.panels.firstWhere((it) => it.id == name);
      // Each draws a text for every value that it is to have, by a condition and as it is, and a button that puts what is to be put there.
      Widget draws(String name) => Blocks(panel: panel(name), app: app, Json([{'values': one['begins'][name].value ?? {}, 'column': {'children': [
        for (final [by, under, value] in sees) if (by.text == name && !value.isNull) ...[
          {'text': {'value': '$name has ${under.text}'}, 'show': {r'$value': under.value, 'equals': value.value}}, {'text': {'spans': [{'value': '$name: ${under.text}: '}, {r'$value': under.value}]}}],
        for (final [by, under, value] in one['put'].list.map((it) => it.list)) if (by.text == name) {'press': {'put': {under.text: value.value}}, 'text': {'value': 'Put ${value.text}'}},
      ]}}]));
      Future<void> shows(Iterable<String> names) async { await tester.pumpWidget(MaterialApp(home: Material(child: Column(children: [for (final name in names) KeyedSubtree(key: ValueKey(name), child: draws(name))])))); await tester.pump(); }
      await shows(['loan', 'desk'].where((it) => it != late));
      for (final it in one['put'].list) { await tester.tap(find.text('Put ${it.list[2].text}')); await tester.pump(); await tester.pump(); }
      if (late.isNotEmpty) await shows(['loan', 'desk']);
      for (final [by, under, value] in sees) {
        expect(panel(by.text).given(under.text), value.value, reason: '${under.text} in ${by.text}');
        if (!value.isNull) { expect(find.text('${by.text} has ${under.text}'), findsOneWidget); expect(find.text('${by.text}: ${under.text}: ${value.text}', findRichText: true), findsOneWidget); }
      }
      await tester.pumpWidget(const SizedBox()); ends(); app.close(); await tester.pump(const Duration(seconds: 30));
    });
  }
  for (final one in Json.of(File('../../schemas/conditions.json').readAsStringSync())['cases'].list) {
    test('a condition: ${one['name'].text}', () {
      final condition = Condition(one['condition']);
      for (final so in [true, false]) { for (final it in one[so ? 'holds' : 'not'].list) { expect(condition.holds(it.value), so, reason: '${it.value}'); } }
    });
  }
}
