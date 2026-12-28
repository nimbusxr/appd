// How `"format": "day"` writes a day, by the cases that every SDK goes through that draws: flutter test, in sdk/dart/blocks.
import 'dart:io';

import 'package:appd/appd.dart';
import 'package:appd_blocks/appd_blocks.dart';
import 'package:appd_blocks/src/words.dart' show dayBy;
import 'package:flutter/material.dart' hide Theme;
import 'package:flutter_test/flutter_test.dart';

void main() {
  for (final one in Json.of(File('../../schemas/days.json').readAsStringSync())['cases'].list) {
    test('a day: ${one['name'].text}', () {
      // (Dart knows the zone of the machine and no other: what clocks show there is handed in.)
      DateTime there(String at) => DateTime.parse(at).toUtc().add(Duration(hours: one['offset'].whole!));
      expect(dayBy(one['date'].isNull ? there(one['time'].text) : DateTime.parse(one['date'].text), there(one['now'].text), 'en_US'), one['is'].text);
    });
  }
  testWidgets('a day has its year only where that is not this one, a date always', (tester) async {
    final year = DateTime.now().year, at = DateTime(year, 1, 7, 12).millisecondsSinceEpoch;
    await tester.pumpWidget(MaterialApp(home: Material(child: Blocks(Json([
      {'text': {'time': at, 'format': 'day'}}, {'text': {'date': '$year-02-07', 'format': 'day'}}, {'text': {'date': '${year + 1}-03-07', 'format': 'day'}}, {'text': {'date': '$year-04-07'}}, {'text': {'time': at, 'format': 'date'}},
    ]), panel: null, app: null))));
    for (final said in ['Jan 7', 'Feb 7', 'Mar 7, ${year + 1}', 'Apr 7, $year', 'Jan 7, $year']) { expect(find.text(said), findsOneWidget, reason: said); }
  });
}
