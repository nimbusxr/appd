/// A whole app for one application: its screens, the ways between them and what a person is told, by the address of its shell.
///
///     void main() => runApp(const AppdScreens(at: 'https://library.example/library/main/desk'));
library;

export 'package:appd/appd.dart';
export 'package:appd_blocks/appd_blocks.dart' show Piece, PieceBuilder;

export 'src/appd_screens.dart' show AppdScreens;
export 'src/code.dart' show QRCode;
export 'src/words.dart' show Words;
