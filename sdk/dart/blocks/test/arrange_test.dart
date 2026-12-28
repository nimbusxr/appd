// Where blocks are, as in a browser: flutter test, in sdk/dart/blocks. The cases are those that the tests in Swift and in Kotlin go through.
import 'dart:io';

import 'package:appd/appd.dart';
import 'package:appd_blocks/appd_blocks.dart';
import 'package:flutter/material.dart' hide Theme;
import 'package:flutter_test/flutter_test.dart';

void main() {
  for (final one in Json.of(File('../../schemas/widths.json').readAsStringSync())['cases'].list) {
    testWidgets(one['name'].text, (tester) async {
      tester.view..physicalSize = const Size(1000, 600)..devicePixelRatio = 1; addTearDown(tester.view.reset);
      final all = <String, String>{}, keys = <String, GlobalKey>{};
      Widget at(BuildContext context, Piece piece) { final says = piece.says; return Align(alignment: Alignment.topLeft, widthFactor: 1, heightFactor: 1, child: SizedBox(key: keys[says['name'].text] ??= GlobalKey(), width: says['wide'].number, height: says['tall'].number)); }
      await tester.pumpWidget(MaterialApp(home: SingleChildScrollView(child: Align(alignment: Alignment.topLeft, child: SizedBox(width: one['panel'].number, child: Blocks(one['blocks'], panel: null, app: null, pieces: {'at': at}))))));
      await tester.pump();
      for (final MapEntry(key: name, value: key) in keys.entries) { final it = tester.getRect(find.byKey(key)); all[name] = [it.left, it.top, it.width, it.height].map((it) => (it * 100).round() / 100).map((it) => it == it.roundToDouble() ? '${it.round()}' : '$it').join(' '); }
      expect(all, {for (final (name, said) in one['at'].entries) name: said.text});
    });
  }
  testWidgets('what cannot say how large it would like to be has the room there is', (tester) async {
    Widget at(BuildContext context, Piece piece) => LayoutBuilder(builder: (context, room) => SizedBox(key: const Key('at'), width: room.maxWidth, height: 20));
    await tester.pumpWidget(MaterialApp(home: SingleChildScrollView(child: Blocks(Json(const [{'row': {'children': [{'text': {'value': ''}, 'style': {'width': 100}}, {'piece': {'name': 'at'}, 'style': {'flex': 1}}]}}]), panel: null, app: null, pieces: {'at': at}))));
    expect(tester.getSize(find.byKey(const Key('at'))).width, 700);
  });
}
