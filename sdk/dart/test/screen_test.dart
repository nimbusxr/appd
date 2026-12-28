// What an app has of the application and its screens, as in sdk/web/test/screen.test.mjs: dart test, in sdk/dart.
import 'package:test/test.dart';

import 'made.dart';

void main() {
  test('what is said of the application is asked for once, and again only when it is another', () async {
    Map<String, Object?> about(String name, Map<String, Object?> shell) => {...desk(name, name), 'shell': shell};
    const red = {'home': 'home', 'accent': 'red', 'version': 'r'}, blue = {'home': 'home', 'accent': 'blue', 'version': 'b'};
    final (app, home, device) = await opened(); String? has() => device.all.last.to.queryParameters['have'];
    home.load(); await soon(); await device.all.last.says(about('home', red));
    home.load(); await soon(); expect(has(), startsWith('shell=r|main/books#said='));
    final was = app.view; await device.all.last.says(about('home', {'same': true, 'version': 'r'})); expect(app.view, same(was));
    // A screen that has nothing yet says what the application has.
    final next = app.screen(app.place(Uri.parse('https://library.example/app/main/desk/tickets'))!); next.listen(() {}); await soon(); expect(has(), 'shell=r');
    await device.all.last.says(about('tickets', blue)); expect([app.view.shell['accent'].text, drawn(next)], ['blue', 'tickets']);
    // It is said to be as it was, and here it is another by now: it is asked for by what is here.
    next.load(); await soon(); await device.all.last.says(about('tickets', {'same': true, 'version': 'r'})); expect([app.view.shell['accent'].text, has()], ['blue', 'shell=b']);
    await device.all.last.says(about('tickets', {'same': true, 'version': 'b'})); expect([app.view.shell['accent'].text, app.screen(app.home) == home], ['blue', true]);
  });
}
