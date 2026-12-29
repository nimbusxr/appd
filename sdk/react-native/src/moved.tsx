// A block that moves: it goes along with a finger or with how far somebody scrolled (`follow`), or takes a moment to change (`transition`).
// Only where it is, how large, how turned and how faint it is changes: a device does that by itself on every frame, without this app's code.
import type { Style } from "@nimbusxr/appd-web/blocks/look";
import { along, lines, number, seen, SIGHT, states, type Line, type Word } from "@nimbusxr/appd-web/blocks/says";
import { useContext, useEffect, useMemo, useRef, useState, type ComponentRef, type ReactNode } from "react";
import { Animated, Easing, Pressable, View, type PressableProps } from "react-native";
import { GestureDetector, type PanGesture } from "react-native-gesture-handler";
import { Here } from "./blocks.tsx";
import { paints } from "./look.ts";
import { useSize, type Size } from "./size.ts";
import type { Block } from "./stage.ts";

const REST: Record<Word, number> = { translateX: 0, translateY: 0, scale: 1, rotate: 0, opacity: 1 }, WORDS = Object.keys(REST) as Word[];
const Button = Animated.createAnimatedComponent(Pressable);

export interface Moves { it: Block; said: Style; style: any; does?: PressableProps; says: object; size?: Size; children?: ReactNode }
export function Moved({ it, said, style, does, says, size, grip, children }: Moves & { grip?: PanGesture }): ReactNode {
  const { stage, scroll } = useContext(Here), ref = useRef<ComponentRef<typeof View>>(null), [place, setPlace] = useState<[number, number]>(), [width] = useState(() => new Animated.Value(0)), [height] = useState(() => new Animated.Value(0)), [there, setThere] = useState(false), last = useRef("");
  const follows = useMemo(() => new Map(lines(it.follow, (name) => (name === SIGHT ? name : stage.named(name))).map((one) => [one.word, one])), [stage, it.follow]);
  const [values] = useState(() => new Map<Word, Animated.Value>());
  const target = (word: Word): number => (number(said[word]) ? said[word] : REST[word]), targets = WORDS.map(target).join();
  // What it says of itself changes in so many milliseconds, where it says how long that takes.
  useEffect(() => {
    for (const word of WORDS) {
      const value = values.get(word), to = target(word);
      if (value) Animated.timing(value, { toValue: to, duration: number(it.transition) ? it.transition : 0, easing: Easing.ease, useNativeDriver: true }).start();
    }
  }, [targets]);
  const sights = !!scroll && [...follows.values()].some((one) => one.name === SIGHT);
  const measure = (): void => { if (sights && scroll.content.current) ref.current?.measureLayout(scroll.content.current, (x, y, w, h) => setPlace((was) => { const now: [number, number] = scroll.across ? [x, w] : [y, h]; return was && was[0] === now[0] && was[1] === now[1] ? was : now; })); };

  const node = (word: Word): any => {
    const one = follows.get(word);
    if (one) return goes(one);
    let value = values.get(word);
    if (!value) { if (target(word) === REST[word] && !states(it).length) return; values.set(word, value = new Animated.Value(target(word))); }
    return value;
  };
  const goes = (one: Line): any => {
    if (one.name === SIGHT) {
      if (!scroll || !place || !scroll.room) return along(one, 0);
      const { from, to } = seen(one, place[0], place[1], scroll.room);
      return scroll.raw.interpolate({ inputRange: from, outputRange: to, extrapolate: "clamp" });
    }
    const { at } = stage.moving(one.name), now = one.from ? at.interpolate({ inputRange: one.from, outputRange: one.to!, extrapolate: "clamp" }) : at;
    return one.share ? Animated.multiply(now, one.word === "translateX" ? width : height) : now;
  };
  const x = node("translateX"), y = node("translateY"), turn = node("rotate"), scale = node("scale"), opacity = node("opacity"), shares = [...follows.values()].some((one) => one.share);
  const transform = [x !== undefined && { translateX: x }, y !== undefined && { translateY: y }, turn !== undefined && { rotate: typeof turn === "number" ? `${turn}deg` : turn.interpolate({ inputRange: [0, 360], outputRange: ["0deg", "360deg"] }) }, scale !== undefined && { scale }].filter(Boolean);
  const laid = useSize(ref, shares || sights || size ? (w, h) => {
    if (last.current !== `${w} ${h}`) { last.current = `${w} ${h}`; width.setValue(w); height.setValue(h); }
    if (shares && !there) setThere(true);
    measure(); size?.(w, h);
  } : undefined);
  useEffect(measure, [sights, scroll?.room]);
  // (Until it is known how large it is, nobody knows where it is either, if it goes by that.)
  const all = [style, { transform }, opacity !== undefined && { opacity }, shares && !there && { opacity: 0 }] as any;
  const drawn = does ? <Button {...does} {...says} ref={ref as any} onLayout={laid} style={all}>{children}</Button> : <Animated.View {...says} ref={ref as any} onLayout={laid} pointerEvents={grip || paints(said) ? "auto" : "box-none"} style={all}>{children}</Animated.View>;
  return grip ? <GestureDetector gesture={grip}>{drawn}</GestureDetector> : drawn;
}
