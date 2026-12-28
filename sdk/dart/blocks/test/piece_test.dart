// What becomes of a piece that the app draws its own way, such as a camera: flutter test, in sdk/dart/blocks.
import 'package:appd/appd.dart';
import 'package:appd_blocks/appd_blocks.dart';
import 'package:flutter/material.dart' hide Theme;
import 'package:flutter_test/flutter_test.dart';

/// It is at work for as long as it is there, as a camera is.
class Lamp extends StatefulWidget {
  const Lamp(this.piece, {super.key});
  static int burning = 0;
  final Piece piece;
  @override State<Lamp> createState() => _LampState();
}
class _LampState extends State<Lamp> {
  @override void initState() { super.initState(); Lamp.burning++; }
  @override void dispose() { Lamp.burning--; super.dispose(); }
  @override Widget build(BuildContext context) => const SizedBox(height: 40);
}

Future<void> shows(WidgetTester tester, Map<String, Object?> block, [PieceBuilder? lamp]) => tester.pumpWidget(MaterialApp(home: Scaffold(body: Blocks(Json([block]), panel: null, app: null, pieces: {'lamp': lamp ?? (_, piece) => Lamp(piece)}))));
Map<String, Object?> button(String label, bool open) => {'text': {'value': label}, 'press': {'put': {'open': open}}};
const lamp = {'piece': {'name': 'lamp', 'says': {}}, 'fallback': {'text': {'value': 'There is no lamp'}}}, whenOpen = {r'$value': 'open', 'equals': true};

void main() {
  setUp(() => Lamp.burning = 0);
  testWidgets('a piece is at work only while it is shown', (tester) async {
    await shows(tester, {'column': {'children': [button('Open the door', true), button('Close the door', false), {'show': whenOpen, 'column': {'children': [lamp]}}]}});
    expect(Lamp.burning, 0);
    await tester.tap(find.text('Open the door', findRichText: true)); await tester.pumpAndSettle(); expect(Lamp.burning, 1);
    await tester.tap(find.text('Close the door', findRichText: true)); await tester.pumpAndSettle(); expect(Lamp.burning, 0);
  });
  testWidgets('a piece in a sheet is at work only while the sheet is open', (tester) async {
    await shows(tester, {'column': {'children': [button('Open', true), {'show': whenOpen, 'close': {'put': {'open': false}}, 'over': {'children': [{'column': {'children': [lamp, button('Close', false)]}}]}}]}});
    expect(Lamp.burning, 0);
    for (var i = 0; i < 2; i++) {
      await tester.tap(find.text('Open', findRichText: true)); await tester.pumpAndSettle(); expect(Lamp.burning, 1);
      await tester.tap(find.text('Close', findRichText: true)); await tester.pumpAndSettle(); expect(Lamp.burning, 0);
    }
  });
  testWidgets('what cannot be here leaves its place to what the component says instead', (tester) async {
    await shows(tester, {'column': {'children': [lamp]}}, (_, piece) { WidgetsBinding.instance.addPostFrameCallback((_) => piece.cannot()); return const Text('A lamp'); });
    await tester.pumpAndSettle();
    expect(find.text('A lamp'), findsNothing); expect(find.text('There is no lamp', findRichText: true), findsOneWidget);
  });
}
