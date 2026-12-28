// What an input has after somebody typed, by the cases that every SDK goes through that draws: flutter test, in sdk/dart/blocks.
import 'dart:convert';
import 'dart:io';

import 'package:appd/appd.dart';
import 'package:appd_blocks/appd_blocks.dart';
import 'package:appd_blocks/src/inputs.dart' show read;
import 'package:flutter/material.dart' hide Theme;
import 'package:flutter_test/flutter_test.dart';

void main() {
  for (final one in Json.of(File('../../schemas/typed.json').readAsStringSync())['cases'].list) {
    test('an input: ${one['name'].text}', () {
      final has = one['typed'].list.fold<Object?>(null, (was, words) => read(words.text, one['kind'].text, was));
      expect(has, one['is'].value); expect(jsonEncode(has), jsonEncode(one['is'].value), reason: 'as it is sent');
    });
  }
  testWidgets('a field that somebody emptied has no words, and one that nobody touched has nothing', (tester) async {
    Map<String, Object?> there(String words, Object? is_) => {'show': {r'$value': 'many', 'equals': is_}, 'text': {'value': words}};
    await tester.pumpWidget(MaterialApp(home: Material(child: Blocks(Json([{'input': {'name': 'many', 'kind': 'number'}}, there('Twelve', 12), there('Emptied', '')]), panel: null, app: null))));
    expect(find.text('Emptied'), findsNothing);
    await tester.enterText(find.byType(TextField), '12'); await tester.pump(); expect(find.text('Twelve'), findsOneWidget);
    await tester.enterText(find.byType(TextField), ''); await tester.pump(); expect(find.text('Twelve'), findsNothing); expect(find.text('Emptied'), findsOneWidget);
  });
}
