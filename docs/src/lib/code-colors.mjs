// The colors of code, light and dark: the logo's. What a language says is blue, what somebody wrote in quotes is a darker or
// a paler blue, and a remark steps back.
const theme = (type, [text, ground, word, quoted, remark]) => ({
	name: `appd-${type}`,
	type,
	colors: { 'editor.background': ground, 'editor.foreground': text },
	tokenColors: [
		{ settings: { foreground: text } },
		{ scope: ['comment', 'punctuation.definition.comment'], settings: { foreground: remark } },
		{ scope: ['string', 'punctuation.definition.string', 'markup.inline.raw'], settings: { foreground: quoted } },
		{ scope: ['keyword', 'storage', 'constant.language', 'constant.numeric', 'variable.language', 'entity.name.tag', 'support.type.property-name', 'punctuation.support.type.property-name'], settings: { foreground: word } },
		{ scope: ['keyword.operator', 'punctuation'], settings: { foreground: text } },
	],
});
export const light = theme('light', ['#15161a', '#f3f3f0', '#2f55ff', '#1f3ab8', '#5b5d66']);
export const dark = theme('dark', ['#f1f1ee', '#1b1d22', '#8199ff', '#c0cbff', '#a3a5ae']);
