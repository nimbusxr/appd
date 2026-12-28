// The question before a device signs something, and what stands on the screen afterwards: flutter test, in starters/flutter.
import 'dart:async';
import 'dart:convert';

import 'package:appd/appd.dart';
import 'package:appd_blocks/appd_blocks.dart' show Blocks;
import 'package:appd_ui/src/agree.dart';
import 'package:appd_ui/src/code.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';

const sentence = 'Hand back Emma at the main library';
const back = {'label': 'Hand it back', 'method': 'POST', 'path': '/returns', 'body': {'loan': 'l-7'}, 'sign': {'agrees': sentence, 'into': 'code', 'came': 'slip'}};

/// A device that carries the application.
class Carries extends Device {
  Carries(this.blocks);
  List<Object?> blocks; var signed = 0;
  @override String recall(String name) => '';
  @override void keep(String name, String value) {}
  @override Stream<String> hear(Uri to, Map<String, String> headers) => Stream.error(StateError('no line'));
  @override Future<Heard> ask(String method, Uri to, Map<String, String> headers, String? body, {Over? over}) async {
    Heard says(Object? it, [int status = 200]) => Heard(status, const {'x-appd': '1'}, jsonEncode(it));
    switch ('$method ${to.pathSegments.last}') {
      case 'GET desk': return says({'shell': {'kind': 'desk', 'home': 'home'}, 'nav': [], 'screen': {'name': 'home'}, 'panels': [{'from': 'main/books', 'id': 'said', 'version': '${blocks.length}', 'blocks': [{'blocks': blocks}]}]});
      case 'POST _present': signed++; final now = DateTime.now().millisecondsSinceEpoch; return says({'id': 's1', 'made': now, 'expires': now + 600000, 'code': 'APPD1:S1'}, 201);
      case 'GET 7': return says({'agrees': sentence, 'slip': null});
      default: return says({'presentations': []});
    }
  }
}
/// An app with these blocks on its screen, for as long as `does` takes.
Future<void> shows(WidgetTester tester, List<Object?> blocks, Future<void> Function(Carries device, Screen home) does) async {
  final device = Carries(blocks), app = AppdApp('https://library.example/@phone/app/main/desk', device: device), home = app.screen(app.home);
  await tester.pumpWidget(MaterialApp(home: Builder(builder: (context) {
    app.agree = (sentence) => asksWhether(context, sentence, yes: 'I agree', no: 'Not now');
    return Material(child: _Heard(app, home));
  })));
  await tester.pump(); await tester.pump();
  await does(device, home);
  await tester.pumpWidget(const SizedBox()); app.close(); await tester.pump(const Duration(minutes: 11));
}
class _Heard extends StatefulWidget { const _Heard(this.app, this.home); final AppdApp app; final Screen home; @override State<_Heard> createState() => _HeardState(); }
class _HeardState extends State<_Heard> {
  late final List<void Function()> _stops;
  @override void initState() { super.initState(); void other() { if (mounted) setState(() {}); } _stops = [widget.app.listen(other), widget.home.listen(other)]; }
  @override void dispose() { for (final stop in _stops) { stop(); } super.dispose(); }
  @override Widget build(BuildContext context) => SingleChildScrollView(child: Column(children: [
    for (final panel in widget.home.view.panels) Blocks(panel.pieces.first['blocks'], panel: panel, app: widget.app, pieces: {'code': (_, piece) => QRCode(piece)}),
  ]));
}
Map<String, Object?> says(String words) => {'text': {'value': words}};

void main() {
  const code = {'piece': {'name': 'code', 'says': {'text': {r'$value': 'code'}, 'below': {'text': {'value': 'Hold it up to the desk'}}}}, 'style': {'width': 200}};
  testWidgets('no code without a yes, and an answer counts only once somebody had time to read', (tester) async {
    await shows(tester, [{'press': back, 'row': {'children': [says('Hand it back')]}}, code], (device, _) async {
    await tester.tap(find.text('Hand it back')); await tester.pump(); await tester.pump(const Duration(milliseconds: 300));
    expect(find.text(sentence), findsOneWidget);
    for (final answer in ['I agree', 'Not now']) { await tester.tap(find.text(answer)); await tester.pump(); expect([device.signed, find.text(sentence).evaluate().length], [0, 1]); }
    await tester.pump(const Duration(milliseconds: 300)); await tester.tap(find.text('Not now')); await tester.pumpAndSettle(); expect([device.signed, find.text(sentence).evaluate().length, find.text('Hold it up to the desk').evaluate().length], [0, 0, 0]);

    // With a keyboard: Escape is a no as well, also once a yes would count.
    await tester.tap(find.text('Hand it back')); await tester.pump(); await tester.pump(const Duration(milliseconds: 600)); expect(find.text(sentence), findsOneWidget);
    await tester.sendKeyEvent(LogicalKeyboardKey.escape); await tester.pumpAndSettle(); expect([device.signed, find.text(sentence).evaluate().length], [0, 0]);

    await tester.tap(find.text('Hand it back')); await tester.pump(); await tester.pump(const Duration(milliseconds: 600));
    await tester.tap(find.text('I agree')); await tester.pumpAndSettle();
    expect([device.signed, find.text('Hold it up to the desk').evaluate().length], [1, 1]);
    expect(tester.getSize(find.byType(QRCode)).width, 200);
    });
  });
  testWidgets('what a component would lay over the screen waits until the question is answered', (tester) async {
    final one = {'press': back, 'row': {'children': [says('Hand it back')]}};
    await shows(tester, [one], (device, home) async {
      await tester.tap(find.text('Hand it back')); await tester.pump();
      // Its component answers with something that lies over the whole screen.
      device.blocks = [one, {'over': {'children': [{'text': {'value': 'I agree to nothing'}}]}}];
      await home.refresh(); await tester.pump(); await tester.pump(const Duration(milliseconds: 600));
      expect([find.text(sentence).evaluate().length, find.text('I agree to nothing').evaluate().length], [1, 0]);
      await tester.tap(find.text('I agree')); await tester.pumpAndSettle();
      expect([device.signed, find.text('I agree to nothing').evaluate().length], [1, 1]);
    });
  });
  testWidgets('the sentence is there where a component wants it, once this device knows it, and what stands around it too', (tester) async {
    await shows(tester, [{'text': {r'$agreed': '7'}}, {'text': {r'$agreed': ''}}], (_, _) async { await tester.pumpAndSettle(); expect(find.text(sentence), findsOneWidget); });
  });
}
