// The page of the shop, the handhelds and the registers in a browser: the same one at every
// address. What is on it, and where, the appd components say; here is what a price and the
// store's floor look like, which @nimbusxr/appd-react knows nothing of.
import { scanner } from "@nimbusxr/appd-pieces/scanner";
import { Cards, components, Icon, icons, start, type Draws } from "@nimbusxr/appd-react";
import "@nimbusxr/appd-react/style.css";
import "./style.css";

const Price = ({ it }: { it: { now: string; was?: string } }) => <span className={it.was ? "price cut" : "price"}>{it.was && <s>{it.was}</s>}{it.now}</span>;
const Priced: Draws = (at) => <Cards {...at} beside={(card) => card.price && <Price it={card.price} />} />;

/** A place in three dimensions: the floor, what stands on it, where you are, and the way. */
const Floor: Draws = ({ it: m }) => {
  // As large as the screen has room for: the plan is seen at an angle, so it is wider than it is drawn.
  const scale = Math.min((Math.min(innerWidth - 48, 1260) * 0.62) / m.floor.w, 380 / m.floor.d), px = (v: number) => `${(v * scale).toFixed(1)}px`, at = (p: any) => ({ left: px(p.x), top: px(p.z) });
  return <div className="map">
    <div className="stage"><div className="floor" style={{ width: px(m.floor.w), height: px(m.floor.d) }}>
      {(m.fixtures ?? []).map((f: any, i: number) => <div key={i} className={`fx${f.goal ? " goal" : ""}`} style={{ ...at(f), width: px(f.w), height: px(f.d), "--h": px(f.h ?? 1.6), "--c": f.color ?? "#d8dee6" } as any}><i className="lid">{f.label}</i><i className="south" /><i className="west" /></div>)}
      {m.door && <span className="door" style={{ left: px(m.door.x - 2), top: px(m.door.z + 0.4) }}>ENTRANCE</span>}
      {m.path?.length > 1 && <svg className="way"><polyline points={m.path.map(([x, z]: number[]) => `${(x * scale).toFixed(1)},${(z * scale).toFixed(1)}`).join(" ")} fill="none" stroke="#1d6ff2" strokeWidth="5" strokeLinecap="round" strokeLinejoin="round" strokeDasharray="2 10" /></svg>}
      {m.pin && <span className="pin" style={at(m.pin)} />}
      {m.you && <span className="you" style={at(m.you)} />}
    </div></div>
    <div className="legend"><strong>{m.title}</strong><span>{m.note}</span></div>
    {m.toward && <div className="toward"><Icon name="pin" /><span><b>{m.toward.label}</b>{m.toward.note && ` · ${m.toward.note}`}</span></div>}
  </div>;
};

start({
  pieces: { scanner },
  components: { ...components, cards: Priced, map: Floor },
  icons: {
    ...icons, bag: "M5 8h14l-1 12H6zM9 8V6a3 3 0 016 0v2", tag: "M3 12V4h8l10 10-8 8zM7.500 7.500h.01", receipt: "M6 3h12v18l-3-2-3 2-3-2-3 2zM9 8h6M9 12h6",
    return: "M9 14l-5-5 5-5M4 9h10a6 6 0 010 12h-3", truck: "M3 6h11v10H3zM14 9h4l3 3v4h-7M7 19a2 2 0 100-4 2 2 0 000 4zM17 19a2 2 0 100-4 2 2 0 000 4z",
    store: "M4 9l1-5h14l1 5M4 9v11h16V9M4 9a2.700 2.700 0 005.300 0 2.700 2.700 0 005.400 0A2.700 2.700 0 0020 9M9 20v-6h6v6",
  },
  words: { answerBack: "Read their receipt", slip: "Receipt code" },
});
