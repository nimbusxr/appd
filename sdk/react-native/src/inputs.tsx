// What somebody types, switches, slides or chooses. It is in the panel under its name as soon as it is there, and a `press` of it is done when
// somebody has finished with it.
import DateTimePicker, { DateTimePickerAndroid } from "@react-native-community/datetimepicker";
import { MenuView } from "@react-native-menu/menu";
import { doing, list, read, written as said } from "@nimbusxr/appd-web/blocks/says";
import { useContext, useReducer, useRef, useState, type ComponentRef, type ReactNode } from "react";
import { Platform, Pressable, Switch, Text, TextInput, View, type GestureResponderEvent } from "react-native";
import { Here } from "./blocks.tsx";
import { day, stepped, way, written } from "./entered.ts";
import { text, type Letters } from "./look.ts";
import { useSize } from "./size.ts";
import type { Block } from "./stage.ts";

const KEYS: Record<string, object> = {
  email: { inputMode: "email", autoComplete: "email", autoCapitalize: "none", autoCorrect: false }, password: { secureTextEntry: true, autoComplete: "current-password", autoCapitalize: "none", autoCorrect: false },
  number: { inputMode: "decimal" }, digits: { inputMode: "numeric" }, pin: { inputMode: "numeric", secureTextEntry: true, autoComplete: "off" }, long: { multiline: true },
};

interface Input { it: Block; kind: string; base: Record<string, any>; letters: Letters }
export function Field({ it, kind, base, letters }: Input): ReactNode {
  const { stage, palette } = useContext(Here), body = it[kind], { name } = body, sends = doing(it.press), label = it.label ?? body.placeholder;
  const its: Its = { body, base, letters, label, value: stage.panel.given(name), put: (now) => stage.takes(name, now), done: () => { if (sends) void stage.does(sends); }, sends: !!sends };
  if (kind === "switch") return <Switch accessibilityLabel={label} value={!!its.value} onValueChange={(now) => { its.put(now); its.done(); }} trackColor={{ true: palette.color("accent"), false: palette.color("line") }} style={base} />;
  return kind === "slider" ? <Slide {...its} /> : kind === "choice" ? <Choice {...its} /> : body.kind === "date" ? <Day {...its} /> : <Typed {...its} />;
}

interface Its { body: Block; base: Record<string, any>; letters: Letters; label?: string; value: unknown; put: (now: unknown) => void; done: () => void; sends: boolean }
function Typed({ body, base, letters, label, value, put, done, sends }: Its): ReactNode {
  const { stage, palette } = useContext(Here), { kind, name } = body, large = kind === "long", is = value === undefined || value === null ? "" : String(value);
  // As it was typed: "3." is no other number than 3, and stays there all the same.
  const words = useRef(is), [, again] = useReducer((n: number) => n + 1, 0), shown = String(read(words.current, kind)) === is ? words.current : is;
  // (One line of it has no height of its own to say: iOS would put the letters at its upper edge.)
  const letter = text(large ? letters : { ...letters, lineHeight: undefined }, palette);
  return <TextInput {...KEYS[kind]} accessibilityLabel={label} aria-invalid={stage.refuses(name)} placeholder={body.placeholder} placeholderTextColor={palette.color("soft")} value={shown}
    onChangeText={(now) => { words.current = now; again(); put(read(now, kind)); }} onFocus={() => stage.focused(name, true)} onBlur={() => stage.focused(name, false)} returnKeyType={sends && !large ? "send" : undefined} onSubmitEditing={large ? undefined : done}
    style={[letter, { padding: 0, ...(large ? { minHeight: 3 * 1.45 * (letters.fontSize ?? 16), textAlignVertical: "top" } : undefined) }, base]} />;
}

const THUMB = 28;
/** It moves with the finger, and asks once it is let go. (React Native has none of its own.) */
function Slide({ body, base, label, value, put, done }: Its): ReactNode {
  const { palette } = useContext(Here), ref = useRef<ComponentRef<typeof View>>(null), [wide, setWide] = useState(0), laid = useSize(ref, setWide);
  const goes = way(body), now = stepped(value, goes), long = goes.most - goes.least, part = long ? (now - goes.least) / long : 0, room = Math.max(1, wide - THUMB), accent = palette.color("accent");
  const to = ({ nativeEvent: { locationX } }: GestureResponderEvent): void => { const next = stepped(goes.least + ((locationX - THUMB / 2) / room) * long, goes); if (next !== now) put(next); };
  const steps = (by: number): void => { put(stepped(now + by * (body.step ? goes.step : long / 10), goes)); done(); };
  return (
    <View ref={ref} onLayout={laid} accessible accessibilityRole="adjustable" accessibilityLabel={label} accessibilityValue={{ text: String(now) }} accessibilityActions={[{ name: "increment" }, { name: "decrement" }]}
      onAccessibilityAction={({ nativeEvent }) => steps(nativeEvent.actionName === "increment" ? 1 : -1)} onStartShouldSetResponder={() => true} onResponderTerminationRequest={() => false} onResponderGrant={to} onResponderMove={to} onResponderRelease={done}
      style={[{ height: 44, alignSelf: "stretch", justifyContent: "center" }, base]}>
      <View pointerEvents="none" style={{ height: 4, borderRadius: 2, marginHorizontal: THUMB / 2, backgroundColor: palette.color("line") }}><View style={{ height: 4, borderRadius: 2, width: `${part * 100}%`, backgroundColor: accent }} /></View>
      <View pointerEvents="none" style={{ position: "absolute", left: part * room, width: THUMB, height: THUMB, borderRadius: THUMB / 2, backgroundColor: accent }} />
    </View>
  );
}

/** One of several, from the menu that the device has for that. */
function Choice({ body, base, letters, label, value, put, done }: Its): ReactNode {
  const { palette } = useContext(Here), options = list(body.options), chosen = options.find((one) => one.value === value);
  const says = { accessible: true, accessibilityRole: "button", accessibilityLabel: label, accessibilityValue: { text: String(chosen?.label ?? "") } } as const;
  return (
    // (On an iPhone all of the menu is one thing to whoever goes by ear, and what is in it is not found.)
    <MenuView {...(Platform.OS === "ios" ? says : undefined)} style={{ alignSelf: "flex-start" }} actions={options.map((one, i) => ({ id: String(i), title: String(one.label ?? one.value), state: one === chosen ? "on" : "off" }))}
      onPressAction={({ nativeEvent }) => { const one = options[Number(nativeEvent.event)]; if (one && one !== chosen) { put(one.value); done(); } }}>
      <View {...says} style={base}><Text style={[text(letters, palette), { color: palette.color("accent") }]}>{`${chosen?.label ?? "…"}  ▾`}</Text></View>
    </MenuView>
  );
}

/** A day, from the device's own calendar. */
function Day({ body, base, letters, label, value, put, done }: Its): ReactNode {
  const { palette } = useContext(Here), at = day(value), takes = (now: Date): void => { put(written(now)); done(); };
  if (Platform.OS === "ios") return <View style={[{ alignItems: "flex-start" }, base]}><DateTimePicker mode="date" display="compact" value={at ?? new Date()} accentColor={palette.color("accent")} accessibilityLabel={label} onValueChange={(_event, now) => takes(now)} /></View>;
  return <Pressable accessibilityRole="button" accessibilityLabel={label} accessibilityValue={{ text: at ? shown(at) : undefined }} onPress={() => DateTimePickerAndroid.open({ mode: "date", value: at ?? new Date(), onValueChange: (_event, now) => takes(now) })} style={base}>
    <Text style={[text(letters, palette), !at && { color: palette.color("soft") }]}>{at ? shown(at) : body.placeholder ?? "…"}</Text>
  </Pressable>;
}
const shown = (at: Date): string => said({ date: written(at) });
