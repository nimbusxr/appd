// Somebody at work in a distribution center, doing what a handheld's screen tells them: for the
// scripts that need a center in which something happened (day.mjs, acceptance/scenes/floor.mjs).

export const KEYS = { rosa: "key-dc-3141", devon: "key-dc-2718", marta: "key-dc-5772", sam: "key-dc-6180", planning: "key-planning-2f61" };

/** What somebody doing this scans or says next: what the job names. */
const says = ({ task: { kind, about, so }, shown }, quantity) => ({
  "put-away": { code: about.to }, "set-aside": { code: about.to },
  refill: { code: so ? about.to : about.from },
  pick: so ? (quantity === undefined ? { code: about.batch } : { quantity }) : { code: about.place },
  "pick-pallet": { code: about.from }, pack: {},
  load: { code: so ? shown.find((piece) => piece.items)?.items[0]?.title : about.door },
  count: { quantity }, check: { quantity },
})[kind];

/** They are given the next piece of work, do what it says step by step, and say it is done. `ask`
 *  (method, path, body) asks as them and answers { status, body }. `at`: what they scan last instead of
 *  what the job names (for a load: which door); `quantity`: how many they say there are. */
export async function work(ask, { at, quantity } = {}) {
  const well = async (asked) => { const r = await asked; if (r.status >= 300) throw new Error(`${r.status} ${JSON.stringify(r.body)}`); return r.body; };
  const home = await well(ask("GET", "/work/mine"));
  let mine = await well(ask("POST", "/work/next", { first: home.next }));
  if (!mine.task) return { kind: null };
  const { id, kind } = mine.task;
  for (;;) {
    const last = !["refill", "pick"].includes(kind) || mine.task.so;
    const r = await ask("POST", `/work/${id}/done`, at && last ? { code: at } : says(mine, quantity));
    if (r.status >= 300) return { kind, status: r.status, said: r.body.error?.message };
    if (r.body.done) return { kind, status: r.status, about: mine.task.about, ...r.body.answer };
    mine = await well(ask("GET", "/work/mine"));
  }
}

/** The same until there is nothing they could do. */
export async function everything(ask) {
  const did = [];
  for (let one; (one = await work(ask)).kind;) {
    if (one.status >= 300) throw new Error(`${one.kind}: ${one.said}`);
    did.push(one);
  }
  return did;
}
