/// Draws what a component made of blocks: rows, columns and layers, letters, pictures and lines, and what can be typed or pressed, in
/// Flutter. When its component says something else, that is there a moment later, and the app is the one it was.
///
///     SingleChildScrollView(child: BlockScreen(app.screen(place), app, pieces: {'scanner': (context, piece) => CameraScanner(piece)}))
///
/// Nothing scrolls but what a component says does. Where something leads, `app.onGo` is told, as everywhere.
library;

export 'src/block_screen.dart' show BlockPanels, BlockScreen;
export 'src/blocks.dart' show Blocks;
export 'src/piece.dart' show AsTallAsWide, Piece, PieceBuilder, PlaceOfBlock, Standing;
export 'src/style.dart' show Theme;
