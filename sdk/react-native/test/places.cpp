// Where React Native puts what is drawn, without a phone: Yoga, which lays out for it, told what React Native tells it.
// In: a line for each view, `<depth> <word> <value> …`, whatever is in a view after it. Out: a line for each, `<x> <y> <width> <height>`, from the first one's corner.
#include <yoga/Yoga.h>
#include <cstdio>
#include <iostream>
#include <map>
#include <sstream>
#include <string>
#include <vector>
using namespace std;

static float number(const string& v) { return stof(v); }
static bool share(const string& v) { return v.back() == '%'; }
#define SIZE(Name) [](YGNodeRef it, const string& v) { v == "auto" ? (void)0 : share(v) ? YGNodeStyleSet##Name##Percent(it, number(v)) : YGNodeStyleSet##Name(it, number(v)); }
#define EDGE(Name, Edge) [](YGNodeRef it, const string& v) { share(v) ? YGNodeStyleSet##Name##Percent(it, YGEdge##Edge, number(v)) : YGNodeStyleSet##Name(it, YGEdge##Edge, number(v)); }
#define PLAIN(Name) [](YGNodeRef it, const string& v) { YGNodeStyleSet##Name(it, number(v)); }
#define WORD(Name, Kind, ...) [](YGNodeRef it, const string& v) { static const map<string, YG##Kind> all __VA_ARGS__; YGNodeStyleSet##Name(it, all.at(v)); }
#define ALIGNS {{"auto", YGAlignAuto}, {"flex-start", YGAlignFlexStart}, {"center", YGAlignCenter}, {"flex-end", YGAlignFlexEnd}, {"stretch", YGAlignStretch}, {"baseline", YGAlignBaseline}}

static const map<string, void (*)(YGNodeRef, const string&)> WORDS = {
  {"width", SIZE(Width)}, {"height", SIZE(Height)}, {"minWidth", SIZE(MinWidth)}, {"maxWidth", SIZE(MaxWidth)}, {"minHeight", SIZE(MinHeight)}, {"maxHeight", SIZE(MaxHeight)},
  {"flexBasis", SIZE(FlexBasis)}, {"flexGrow", PLAIN(FlexGrow)}, {"flexShrink", PLAIN(FlexShrink)}, {"aspectRatio", PLAIN(AspectRatio)},
  {"left", EDGE(Position, Left)}, {"top", EDGE(Position, Top)}, {"right", EDGE(Position, Right)}, {"bottom", EDGE(Position, Bottom)},
  {"marginLeft", EDGE(Margin, Left)}, {"marginTop", EDGE(Margin, Top)}, {"marginRight", EDGE(Margin, Right)}, {"marginBottom", EDGE(Margin, Bottom)},
  {"paddingLeft", EDGE(Padding, Left)}, {"paddingTop", EDGE(Padding, Top)}, {"paddingRight", EDGE(Padding, Right)}, {"paddingBottom", EDGE(Padding, Bottom)},
  {"borderWidth", [](YGNodeRef it, const string& v) { YGNodeStyleSetBorder(it, YGEdgeAll, number(v)); }}, {"gap", [](YGNodeRef it, const string& v) { YGNodeStyleSetGap(it, YGGutterAll, number(v)); }},
  {"flexDirection", WORD(FlexDirection, FlexDirection, {{"row", YGFlexDirectionRow}, {"column", YGFlexDirectionColumn}})},
  {"flexWrap", WORD(FlexWrap, Wrap, {{"wrap", YGWrapWrap}, {"nowrap", YGWrapNoWrap}})},
  {"position", WORD(PositionType, PositionType, {{"absolute", YGPositionTypeAbsolute}, {"relative", YGPositionTypeRelative}})},
  {"overflow", WORD(Overflow, Overflow, {{"visible", YGOverflowVisible}, {"hidden", YGOverflowHidden}, {"scroll", YGOverflowScroll}})},
  {"alignItems", WORD(AlignItems, Align, ALIGNS)}, {"alignSelf", WORD(AlignSelf, Align, ALIGNS)},
  {"justifyContent", WORD(JustifyContent, Justify, {{"flex-start", YGJustifyFlexStart}, {"center", YGJustifyCenter}, {"flex-end", YGJustifyFlexEnd}, {"space-between", YGJustifySpaceBetween}, {"space-around", YGJustifySpaceAround}, {"space-evenly", YGJustifySpaceEvenly}})},
};

static void says(YGNodeRef it, float x, float y) {
  x += YGNodeLayoutGetLeft(it); y += YGNodeLayoutGetTop(it);
  printf("%g %g %g %g\n", x, y, YGNodeLayoutGetWidth(it), YGNodeLayoutGetHeight(it));
  for (size_t i = 0; i < YGNodeGetChildCount(it); i++) says(YGNodeGetChild(it, i), x, y);
}

int main() {
  YGConfigRef config = YGConfigNew();
  // (As `YogaLayoutableShadowNode` does where nobody asks it to go by the web's rules to the letter.)
  YGConfigSetErrata(config, YGErrataAll); YGConfigSetPointScaleFactor(config, 1);
  vector<YGNodeRef> in;
  for (string line; getline(cin, line);) {
    istringstream one(line); size_t depth; one >> depth;
    YGNodeRef it = YGNodeNewWithConfig(config);
    for (string word, value; one >> word >> value;) {
      auto set = WORDS.find(word);
      if (set == WORDS.end()) { cerr << "nobody said what " << word << " does to where something is\n"; return 1; }
      set->second(it, value);
    }
    in.resize(depth);
    if (depth) YGNodeInsertChild(in.back(), it, YGNodeGetChildCount(in.back()));
    in.push_back(it);
  }
  YGNodeCalculateLayout(in.front(), YGUndefined, YGUndefined, YGDirectionLTR);
  says(in.front(), 0, 0);
}
