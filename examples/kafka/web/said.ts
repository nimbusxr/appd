// What a component of the console can put on a screen, and this draws. Each piece is an object with one key, the name it has in `Pieces`.
//
// Everything that has a meaning is the component's to say: every word, what is counted, where something leads. Here is only how
// it looks. So a number comes as a number, and a time as milliseconds since 1970: how they are written depends on who looks, and where.
import type { Action, Piece, Place } from "@nimbusxr/appd-web";

/** How a value is written. `id`: a number that is a name, as it is. `code`: letter by letter. `many`: a count. `rate`: so many a second. `size`: bytes. `moment`: a point in time, to the millisecond. `when`: a
 *  point in time, as near as one wants to know. `span`: a length of time in milliseconds. `data`: text that is JSON, or any other. `past`: what a count was over time. */
export type As = "text" | "name" | "code" | "id" | "many" | "number" | "rate" | "size" | "moment" | "when" | "span" | "data" | "past";
/** What waits to be read is `wait`; what is broken, or would be lost, `bad`; what matters less `quiet`. */
export type Tone = "wait" | "bad" | "quiet";
export type Sign = "broken" | "warn" | "ok" | "moving" | "empty";
/** A value, or a value that says more: `before` is a quiet word in front of it, `none` what to read where there is no value, `says` what it means, `past` what it was at other times, the newest last
 *  (null: nobody looked). `most`: what the strongest colour stands for in it, so that those with the same can be compared. */
export type Cell = Plain | { is?: Plain; before?: string; none?: string; tone?: Tone; sign?: Sign; says?: string; past?: (number | null)[]; most?: number; to?: Place };
export type Plain = string | number | null;

/** `rank`: 1 matters most. Where there is not enough room, the others go first. `by`: whose it is, where another
 *  team added it. Such a one never takes the place of another: where no room is left for it, what is in it is on a line of its own, below what comes before it. Of what was over time: `step`, so many milliseconds from one to the next; and
 *  whether it is `wide`: then it takes the room there is, and has the times above it. `some`: often nothing is in it, and then it is not there. */
export interface Column { name: string; label: string; as: As; rank: number; sorts?: boolean; step?: number; wide?: boolean; by?: By; some?: boolean }
/** `kinds`: which of the table's kinds it is of. `find`: what it is found by, besides what is written in it. `in`: the row it belongs to, by its id: it is
 *  below that one, and there only while that one is open, which it is from the beginning if it says `open`. */
export interface Row { id: string; to?: Place; cells: Cell[]; kinds?: string[]; find?: string; in?: string; open?: boolean }
/** Some rows of a feed. `next`: what to ask with for those after the last of them; none: that was all. `live`: for those that come new.
 *  `looks`: something was looked for. `notes`: what one has to know of them, that some are not there and why: each is said once. */
export interface Rows { rows: Row[]; next?: string | null; live?: string | null; facts?: Fact[]; looks?: boolean; notes?: Note[] }

export interface Table {
  /** What it is a table of, for whoever listens; and what one of them is called, where they are counted at its foot. */
  label: string;
  one?: string;
  columns: Column[];
  rows: Row[];
  /** By which column it is sorted, before anybody chooses. Without, it stays as it comes. */
  sorted?: { by: string; down: boolean };
  /** What one can look for in it. */
  find?: string;
  /** Some of the rows, under a name of their own. */
  kinds?: { is: string; label: string }[];
  /** A row opens beside the table, and not in its place. */
  beside?: boolean;
  foot?: Fact[];
  none?: Nothing;
}
/** A table with more rows than anybody sends at once. It goes on as far as one scrolls, and new ones come before the first. */
export interface Feed {
  label: string;
  columns: Column[];
  /** What it is asked with: `after` (what `next` or `live` said; nothing for the first of them), and what is filled in, by its name: a text, or a list in JSON. */
  ask: Action;
  /** The first of them, where they are known already. */
  first?: Rows | null;
  /** Where a row leads that does not say so itself. What is open in it, "{cells.1}", is of the row. */
  to?: Place;
  inputs?: Input[];
  /** What is filled in from the beginning; and the place of this screen with a part that is open, "{asked}": what is filled in goes there, "from=oldest&find=total>100", so that a
   *  link says it too. In what is filled in, %, & and / are written as in a query. */
  filled?: Filled;
  self?: { to: Place };
  over?: Over;
  /** The name of a column, whose order they are put in, the lowest first: for one that is gathered from several places, each in an order of its own. It is asked for until all of it is there. */
  order?: string;
  /** New ones are asked for every so many seconds. */
  every?: number;
  beside?: boolean;
  /** What it says of itself: that new ones come by themselves, how many are newer and how one sees them, how many were found, and to stop and to go on looking. */
  says: { live: string; newer: string; show: string; found: string; stop: string; on: string };
  /** There is nothing at all; or nothing that was looked for. */
  none: Nothing;
  missed: Nothing;
}
export type Filled = Record<string, string | string[]>;
/** How many there were when, above a feed. `ask` gives them as `Counted`, of the last `span` milliseconds: one of `spans`, `span` before anybody chooses. Pressed at a time, the feed
 *  begins there: the input called `fills` gets `is`, and the time after it. */
export interface Over { label: string; ask: Action; fills: string; is: string; span: number; spans: { label: string; is: number }[] }
export interface Counted { from: number; step: number; counts: number[] }
/** Something to fill in: a text, if there are no `options`. `options`: one of these; one that `asks` for a value has it put after what it `is`. `live`: new ones can come in by themselves
 *  then. `many`: several, and all of them count. */
export interface Input { name: string; label: string; options?: { is: string; label: string; asks?: { label: string; as: As }; live?: boolean }[]; many?: boolean }
/** Of a feed, over all the answers: `adds` counts them together, `stays` is what the first one said. `before`: the label comes first. */
export interface Fact { label: string; is: Cell; as: As; adds?: boolean; stays?: boolean; before?: boolean }
export interface Nothing { title: string; text?: string; sign?: Sign }
/** `trail`: what this is in, from the outside in. `more`: what can be done with it, behind one button if there are several; one that `loses` something for good comes last. */
export interface Head { more?: { label: string; ways: (Way & { loses?: boolean })[] }; title: string; trail?: { label: string; to: Place }[]; mono?: boolean; text?: string; facts?: Fact[]; state?: { text: string; sign?: Sign; tone?: Tone } }
export interface Tab { label: string; to: Place; here?: boolean; count?: number | null }
/** What belongs to what. `code`: the names are read letter by letter too. */
export interface Pairs { title?: string; pairs: Fact[]; code?: boolean }
/** A text to be read as it is. JSON is laid out in lines, and nothing in it is another way than it was. `was`: what it said before: then the lines that are new, and those that are gone, are told apart. */
export interface Code { title: string; text?: string; was?: string | null; as?: "json" | "text" | "bytes" | "trace" | string; note?: string; none?: string }
/** This screen is shown beside the one at that place, where there is room for both. */
export interface Beside { to: Place }
/** What is on this screen is another way a moment later, and nobody tells: it is asked for again every so many seconds, while somebody looks at it. */
export interface Again { every: number }
/** Something to know about what follows: what is so, since when, and where one looks next. `by`: whose it is, where another team says it. */
export interface Note { by?: By; title: string; text?: string; sign?: Sign; tone?: Tone; facts?: Fact[]; ways?: Way[] }
export interface Way { label: string; to: Place; beside?: boolean }
/** What takes a while to find out: the rest of the screen is there meanwhile, and this says what `until` says. Then what `ask` answers takes its place, a note as well.
 *  `to`: where a way in that leads which does not say so itself. What is open in it, "{offset}", is of the answer. */
export interface Later { ask: Action; until: Note; to?: Place }
/** Whose something is: a team, the component of theirs that made it, and which release of it that is. `title`: what they call it. */
export interface By { team?: string; from: string; title?: string; release?: { name: string; version: string } }
/** Everybody can see here what other teams than `own` put on a screen. `ask`: where one asks each of them. `label` and `title` are the switch's, which `key` turns too. */
export interface Teams { own: string; label: string; title: string; key: string; ask?: Record<string, string>; says: { some: string; none: string; done: string; team: string; component: string; release: string; ask: string } }
/** Which of several alike all of a screen is of, and the others. `loud`: that is not to be overlooked. */
export interface Which { label: string; is: string; tag?: string; loud?: boolean; of: { label: string; tag?: string; here?: boolean; to: Place }[] }
/** What went wrong. Where a screen begins with it, it is all there is on that screen: what is wrong with the rest of it is the same. `ways`: where one goes from there. */
export interface Trouble { title: string; text?: string; sign?: Sign; ways?: Way[] }

/** Something that can be done, and what is to be filled in for it. `would`: what it would come to, before anything is filled in. Each time an input that `tries` asks for is another way, `tries`
 *  says it anew (a `Would`). The first of `does` does it, and is called what `would` calls its button; the others are there in any case. */
export interface Form { name: string; inputs: Field[]; would: Would; tries?: Action; does: Action[] }
/** `is`: what is in it at first. `says`: a word below it. `match`: until exactly that is written in it, nothing is done. `options`: one of these. `long`: a sentence or two. `when`: it is there only while another input
 *  is one of these. A `number` goes out as one, and a `moment` as milliseconds since 1970. `data` is a text
 *  that is JSON, or any other, and JSON is laid out in lines when somebody begins with it. */
export interface Field { name: string; label: string; is?: string; says?: string; match?: string; as?: "number" | "code" | "moment" | "data"; when?: { input: string; is: string[] }; options?: { is: string; label: string }[]; long?: boolean; secret?: boolean }
/** `button`: what doing it is called; null, it cannot be done, and `pieces` say why. `idle`: there is nothing to do yet, and the button waits. `lose`: something is gone for good then. `quiet`: it is not what
 *  one would do first here. */
export interface Would { pieces: Piece[]; button: string | null; idle?: boolean; lose?: boolean; quiet?: boolean }
/** What becomes another way: what it `was`, and what it `is` then. */
export interface Turns { label: string; was: string; is: string; of: { label: string; was: Cell; is: Cell; as: As }[] }

export interface Pieces { form: Form; figures: Fact[]; turns: Turns; head: Head; tabs: Tab[]; table: Table; feed: Feed; pairs: Pairs; code: Code; beside: Beside; again: Again; note: Note; later: Later; teams: Teams; which: Which; trouble: Trouble }
