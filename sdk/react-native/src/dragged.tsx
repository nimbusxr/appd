// A block that somebody can drag (`drag`). The finger moves what goes along with it without this app's code; that is asked where it is to come to
// rest once the finger is gone, and does what is said there.
import { ends, nearest, number, stops } from "@nimbusxr/appd-web/blocks/says";
import { useContext, useLayoutEffect, useMemo, useRef, type ReactNode } from "react";
import { Animated } from "react-native";
import { usePanGesture } from "react-native-gesture-handler";
import { Here } from "./blocks.tsx";
import { Moved, type Moves } from "./moved.tsx";
import { between, type Block, type Moving } from "./stage.ts";

interface Grip { name: string; says: Block; across: boolean; it: Moving }
/** How far a finger goes before it is one that drags, and not one that presses, or scrolls the other way. */
const SURE = 8;

export function Dragged(its: Moves & { padding: { across: [number, number]; down: [number, number] } }): ReactNode {
  const { stage } = useContext(Here), { it, padding } = its, { drag } = it, now = useRef({ holds: false, caught: false });
  const grips = useMemo<Grip[]>(() => (["x", "y"] as const).flatMap((axis) => {
    const says = drag?.[axis];
    if (typeof says?.name !== "string") return [];
    const name = stage.named(says.name);
    return [{ name, says, across: axis === "x", it: stage.moving(name) }];
  }), [stage, drag]), names = grips.map(({ says }) => says.name).join("|");
  const at = ({ name }: Grip): number => { const value = stage.panel.given(name); return number(value) ? value : 0; };
  const rested = useRef(new Map<string, number>()).current;
  useLayoutEffect(() => { for (const one of grips) { if (!number(stage.panel.given(one.name))) stage.panel.put(one.name, between(0, ...ends(one.says))); rested.set(one.name, at(one)); } }, [names]);
  // It is not there any more, and neither is how far it was dragged.
  useLayoutEffect(() => () => { for (const name of names ? names.split("|") : []) stage.anew(name); }, [names]);

  /** It comes to rest at the stop where it would have got to, and what that one says is done. Where that is refused, it goes back. */
  const rests = (one: Grip, from: number, speed: number): void => {
    const stop = nearest(stops(one.says), from + speed * 150);
    goes(one, stop ? stop.at : between(from + speed * 100, ...ends(one.says)), speed, stop);
  };
  const goes = (one: Grip, to: number, speed: number, stop?: Block): void => {
    const was = rested.get(one.name) ?? to;
    stage.runs(one.name, to, speed, () => {
      rested.set(one.name, to);
      if (stop?.press && to !== was) void stage.does(stop.press).then((what) => { if (what === "refused" || what === "unreachable") stage.runs(one.name, was, 0, () => rested.set(one.name, was)); });
    });
  };
  const x = grips.find(({ across }) => across), y = grips.find(({ across }) => !across), sure: [number, number] = [-SURE, SURE];
  /** Where the finger is, as one of its numbers. */
  const under = ({ across, it }: Grip, e: { x: number; y: number }): number => ((across ? e.x : e.y) - (it.edge ?? 0)) / it.size;
  const pan = usePanGesture({
    useAnimated: true, disableReanimated: true, maxPointers: 1, ...(x ? { activeOffsetX: sure } : { failOffsetX: sure }), ...(y ? { activeOffsetY: sure } : { failOffsetY: sure }),
    // What is on its way stays under the finger.
    onBegin: () => {
      const caught = grips.filter((one) => stage.catches(one.name));
      for (const one of grips) if (!caught.includes(one)) rested.set(one.name, at(one));
      now.current = { holds: false, caught: caught.length > 0 };
    },
    onActivate: () => { now.current.holds = true; },
    onUpdate: useMemo(() => Animated.event([{ nativeEvent: { handlerData: Object.fromEntries(grips.map(({ says, across, it }) => [says.jump ? (across ? "x" : "y") : across ? "translationX" : "translationY", it.pull])) } }], { useNativeDriver: true }), [grips]) as any,
    onFinalize: (e) => {
      const { holds, caught } = now.current, end = e as typeof e & { velocityX?: number; velocityY?: number; translationX?: number; translationY?: number };
      for (const one of grips) {
        // (What it added in the last moment has not been heard of yet.)
        stage.lets(one.name, holds && !e.canceled ? (one.says.jump ? (one.across ? e.x : e.y) : one.across ? end.translationX : end.translationY) : undefined);
        // (Touched and let go: what jumps goes there, and what was on its way goes on.)
        if (holds) rests(one, e.canceled ? rested.get(one.name) ?? at(one) : at(one), e.canceled ? 0 : ((one.across ? end.velocityX : end.velocityY) ?? 0) / one.it.size / 1000);
        else if (one.says.jump && !e.canceled) rests(one, between(under(one, e), ...ends(one.says)), 0);
        else if (caught) rests(one, at(one), 0);
      }
    },
  });
  // Whoever does not drag has what there is to do by its name.
  const named = grips.flatMap((one) => stops(one.says).filter(({ label }) => label).map((stop) => ({ one, stop, name: `${one.name} ${stop.at}` })));
  const says = named.length ? { ...its.says, accessibilityActions: named.map(({ name, stop }) => ({ name, label: String(stop.label) })), onAccessibilityAction: ({ nativeEvent }: { nativeEvent: { actionName: string } }) => { const by = named.find(({ name }) => name === nativeEvent.actionName); if (by) goes(by.one, by.stop.at, 0, by.stop); } } : its.says;
  const sized = (width: number, height: number): void => {
    for (const one of grips) {
      const [before, after] = one.says.jump ? padding[one.across ? "across" : "down"] : [0, 0];
      stage.sized(one.name, one.says.ofSize ? (one.across ? width : height) - before - after || 300 : 1, one.says.jump ? before : undefined);
    }
    its.size?.(width, height);
  };
  return <Moved {...its} says={says} size={sized} grip={pan} />;
}
