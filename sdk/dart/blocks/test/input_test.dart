// What an input has: what its component says, until somebody types. flutter test, in sdk/dart/blocks. The same case is in the tests in Swift and in Kotlin.
import 'package:appd/appd.dart';
import 'package:appd_blocks/src/stage.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  const field = '"input": { "name": "title" }';
  for (final says in ['{ $field, "values": { "title": "Emma" } }', '{ "column": { "children": [{ $field }] }, "values": { "title": "Emma" } }', '{ "input": { "name": "title", "value": "Emma" } }']) {
    test('an input has what its component said for it, until somebody types: $says', () {
      final stage = Stage(); Object? title() => stage.entries.value('title');
      stage.take(Json.of('[$says]')); expect(title(), 'Emma');
      stage.entries.put('title', 'Emma, or', null, typed: true);
      stage.take(Json.of('[{ "column": { "children": [$says, { "text": { "value": "Something else is new" } }] } }]')); expect(title(), 'Emma, or', reason: 'what was typed stays');
      stage.take(Json.of('[${says.replaceAll('Emma', 'Persuasion')}]')); expect(title(), 'Persuasion', reason: 'its component says something else');
      stage.take(Json.of('[{ $field }]')); expect(title(), null, reason: 'its component says nothing any more');
    });
  }
}
