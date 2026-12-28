// What somebody hears of a screen who does not see it: flutter test, in sdk/dart/blocks.
import 'package:appd/appd.dart';
import 'package:appd_blocks/appd_blocks.dart';
import 'package:flutter/material.dart' hide Theme;
import 'package:flutter_test/flutter_test.dart';

Future<void> shows(WidgetTester tester, Map<String, Object?> blocks) => tester.pumpWidget(MaterialApp(home: SingleChildScrollView(child: Blocks(Json([blocks]), panel: null, app: null))));

/// A book on a card that opens it, and that is pulled aside to give it back.
const card = {'key': 'persuasion', 'layers': {'children': [
  {'row': {'children': [{'role': 'none', 'text': {'value': 'Give it back'}}]}},
  {'column': {'children': [{'layers': {'children': [
    {'press': {'to': 'book/persuasion'}, 'column': {'children': [
      {'style': {'height': 150}, 'layers': {'children': [{'style': {'background': 'accent'}, 'column': {'children': []}}, {'column': {'children': [{'role': 'heading', 'text': {'value': 'Persuasion'}}, {'text': {'value': 'Jane Austen, 1817'}}]}}]}},
      {'text': {'spans': [{'value': 'Due back on '}, {'value': 'Friday'}]}}]}},
    {'role': 'button', 'press': {'method': 'POST', 'body': {}}, 'style': {'opacity': 0}, 'text': {'value': 'Give it back'}}]}}]}, 'drag': {'x': {'name': 'back', 'ofSize': true, 'stops': [{'at': 0}, {'at': -1, 'label': 'Give it back', 'press': {'method': 'POST', 'body': {}}}]}}}]}};

void main() {
  testWidgets('a card is one button, with all its words, wherever it stands', (tester) async {
    final hears = tester.ensureSemantics();
    await shows(tester, {'grid': {'children': [card]}});
    expect(find.bySemanticsLabel(RegExp('Persuasion\nJane Austen, 1817\nDue back on Friday')), findsOneWidget);
    hears.dispose();
  });
  testWidgets('a button that has a name is heard by that, and not by its words as well', (tester) async {
    final hears = tester.ensureSemantics();
    await shows(tester, {'press': {'to': 'lend/persuasion', 'label': 'Lend Persuasion'}, 'row': {'children': [{'text': {'value': 'Lend it'}}]}});
    expect(find.bySemanticsLabel('Lend Persuasion'), findsOneWidget); expect(find.bySemanticsLabel(RegExp('Lend it')), findsNothing);
    hears.dispose();
  });
  testWidgets('what can be pressed in a button is heard by itself, and pressed', (tester) async {
    final hears = tester.ensureSemantics();
    for (final label in [null, 'Emma, on a shelf']) {
      Map<String, Object?> there(String words, String name) => {'show': {r'$value': name, 'equals': true}, 'text': {'value': words}};
      await tester.pumpWidget(const SizedBox());
      await shows(tester, {'column': {'children': [
        {'press': {'put': {'open': true}}, 'label': ?label, 'column': {'children': [{'text': {'value': 'Emma'}}, {'row': {'children': [{'text': {'value': 'Jane Austen'}}, {'press': {'put': {'saved': true}}, 'text': {'value': 'Save'}}]}}]}},
        there('It is open', 'open'), there('It is saved', 'saved')]}});
      final card = find.bySemanticsLabel(label ?? 'Emma\nJane Austen');
      for (final one in [card, find.bySemanticsLabel('Save')]) { expect(tester.getSemantics(one), containsSemantics(isButton: true, hasTapAction: true)); }
      if (label != null) expect(find.bySemanticsLabel(RegExp('Jane Austen')), findsNothing);
      tester.semantics.tap(find.semantics.byLabel('Save')); await tester.pump(); expect(find.bySemanticsLabel('It is saved'), findsOneWidget); expect(find.bySemanticsLabel('It is open'), findsNothing);
      tester.semantics.tap(find.semantics.byLabel(label ?? 'Emma\nJane Austen')); await tester.pump(); expect(find.bySemanticsLabel('It is open'), findsOneWidget);
    }
    hears.dispose();
  });
  testWidgets('one of several is heard in its group, and which is chosen', (tester) async {
    final hears = tester.ensureSemantics();
    await shows(tester, {'label': 'Which shelf?', 'values': {'shelf': 'Middle'}, 'column': {'children': [for (final one in ['Top', 'Middle']) {'text': {'value': one}, 'press': {'put': {'shelf': one}}, 'role': 'radio'}]}});
    void chosen(String name) { for (final one in ['Top', 'Middle']) { expect(tester.getSemantics(find.bySemanticsLabel(one)), containsSemantics(isInMutuallyExclusiveGroup: true, hasCheckedState: true, isChecked: one == name, isButton: false, hasTapAction: true)); } }
    expect(find.bySemanticsLabel('Which shelf?'), findsOneWidget); chosen('Middle');
    tester.semantics.tap(find.semantics.byLabel('Top')); await tester.pump(); chosen('Top');
    hears.dispose();
  });
  testWidgets('a group that has a name keeps the buttons and the fields in it', (tester) async {
    final hears = tester.ensureSemantics();
    await shows(tester, {'label': 'Ways to find a book', 'row': {'children': [{'text': {'value': 'By its number'}}, {'press': {'to': 'scan'}, 'text': {'value': 'Scan it'}}, {'column': {'children': [{'label': 'Number', 'input': {'name': 'number'}}]}}]}});
    for (final it in ['Ways to find a book', 'By its number', 'Scan it']) { expect(find.bySemanticsLabel(it), findsOneWidget, reason: it); }
    expect(tester.getSemantics(find.bySemanticsLabel('Scan it')), containsSemantics(isButton: true, hasTapAction: true));
    expect(find.descendant(of: find.bySemanticsLabel('Ways to find a book'), matching: find.byType(EditableText)), findsOneWidget);
    hears.dispose();
  });
  testWidgets('a group that has a name, and nothing to do in it, is heard as one', (tester) async {
    final hears = tester.ensureSemantics();
    await shows(tester, {'label': 'Three of five copies are here', 'row': {'children': [{'text': {'value': '3'}}, {'text': {'value': '/ 5'}}]}});
    expect(find.bySemanticsLabel('Three of five copies are here'), findsOneWidget); expect(find.bySemanticsLabel(RegExp('5')), findsNothing);
    hears.dispose();
  });
}
