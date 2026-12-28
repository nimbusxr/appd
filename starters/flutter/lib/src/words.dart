import 'package:appd/appd.dart' show Link, Told;

/// What is said where the application says nothing of its own.
class Words {
  const Words({
    this.back = 'Back', this.done = 'Done', this.refused = 'That could not be done', this.kept = 'Kept on this device until there is a connection', this.waiting = 'One moment…', this.unreachable = 'Could not connect. Try again.',
    this.denied = "Only this device's owner can do that", this.unlocked = 'Set a lock for this device first: that is how it knows its owner', this.unasked = 'This app has no way to ask for that, so nothing was done',
    this.read = 'Read', this.unread = 'That code could not be read', this.agrees = 'I agree', this.notNow = 'Not now',
    this.missing = 'Nothing is here', this.notAnAddress = "That is not a screen's address", this.away = 'This needs a connection',
    this.offline = 'Offline. This device goes on working.', this.offlineWaiting = _waiting, this.unapplied = _unapplied,
  });
  /// [agrees] and [notNow]: the two answers to whether somebody agrees to what their device is to sign.
  final String back, done, refused, kept, waiting, unreachable, denied, unlocked, unasked, read, unread, agrees, notNow, missing, notAnAddress, away, offline;
  final String Function(int count) offlineWaiting, unapplied;
  static String _waiting(int count) => 'Offline. $count ${count == 1 ? 'change' : 'changes'} will be sent when you are back.';
  static String _unapplied(int count) => '$count ${count == 1 ? 'change' : 'changes'} made offline could not be applied.';
  /// What there is to say about the connection, if anything.
  String? link(Link link) => link.down ? (link.waiting == 0 ? offline : offlineWaiting(link.waiting)) : link.unapplied > 0 ? unapplied(link.unapplied) : null;
  String of(Told what) => switch (what) { Told.done => done, Told.refused => refused, Told.kept => kept, Told.waiting => waiting, Told.unreachable => unreachable, Told.denied => denied, Told.unlocked => unlocked, Told.unasked => unasked, Told.read => read, Told.unread => unread, Told.notAnAddress => notAnAddress };
}
