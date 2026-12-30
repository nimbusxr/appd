// @ts-check
import { satteri } from '@astrojs/markdown-satteri';
import starlight from '@astrojs/starlight';
import { defineConfig } from 'astro/config';
import starlightLinksValidator from 'starlight-links-validator';
import starlightLlmsTxt from 'starlight-llms-txt';
import { dark, light } from './src/lib/code-colors.mjs';
import { early, languages } from './src/lib/languages.mjs';

export default defineConfig({
	site: 'https://appd.nimbusxr.us',
	trailingSlash: 'ignore',
	// What of a page is of one language only, Rust, Go or Kotlin, is shown to whoever picked that one.
	markdown: { processor: satteri({ mdastPlugins: [languages] }) },
	integrations: [
		starlight({
			title: 'appd',
			description: 'appd runs an application as a set of components, each built, released and removed on its own, also where there is no connection.',
			favicon: '/favicon.svg',
			// What a link to a page shows where somebody shares it: a picture with the logo and the front page's first words (public/og.png).
			head: [{ tag: 'script', content: early }, ...Object.entries({ 'og:image': 'https://appd.nimbusxr.us/og.png', 'og:image:type': 'image/png', 'og:image:width': '1200', 'og:image:height': '630', 'og:image:alt': 'appd, in beta. Change anything. Stop nothing.' })
				.map(([property, content]) => (/** @type {const} */ ({ tag: 'meta', attrs: { property, content } })))],
			customCss: ['./src/styles/custom.css'],
			components: { Hero: './src/components/Hero.astro', PageTitle: './src/components/PageTitle.astro', SiteTitle: './src/components/SiteTitle.astro', SocialIcons: './src/components/Kinds.astro', LanguageSelect: './src/components/CodeLanguage.astro' },
			expressiveCode: {
				themes: [dark, light],
				// What is typed and what is printed has no window drawn around it, and long lines of it are broken. A file has
				// its name above it, and its lines are as they are: 76 characters fit.
				defaultProps: { overridesByLang: { 'sh,console': { frame: 'none', wrap: true } } },
				styleOverrides: { textMarkers: { lineMarkerAccentWidth: '0', markBackground: 'var(--sl-color-accent-low)', insBackground: 'var(--sl-color-accent-low)', delBackground: 'var(--stage)', insDiffIndicatorColor: 'var(--blue-left)', delDiffIndicatorColor: 'var(--sl-color-gray-3)' }, borderRadius: '0', borderWidth: '0', codeFontFamily: 'var(--__sl-font-mono)', codeFontSize: '0.875rem', codeLineHeight: '1.65', codePaddingBlock: '1.1rem', codePaddingInline: '1.4rem', codeBackground: 'var(--pane)', frames: { shadowColor: 'transparent', frameBoxShadowCssValue: 'none', editorBackground: 'var(--pane)', terminalBackground: 'var(--pane)', editorActiveTabBackground: 'var(--pane)', editorActiveTabForeground: 'var(--sl-color-white)', editorTabBarBackground: 'transparent', editorActiveTabIndicatorTopColor: 'transparent', editorActiveTabIndicatorBottomColor: 'transparent', editorTabBarBorderBottomColor: 'transparent', editorTabBarBorderColor: 'transparent' } },
			},
			editLink: { baseUrl: 'https://github.com/nimbusxr/appd/edit/main/docs/' },
			lastUpdated: false,
			credits: false,
			plugins: [
				starlightLinksValidator(),
				starlightLlmsTxt({ projectName: 'appd', description: 'An application framework: components that are built, released and removed on their own, composed into one application, with or without a connection.' }),
			],
			// Every page is listed here (`npm run check:sidebar`): one that is left out is one nobody finds.
			sidebar: [
				{ label: 'Tutorials', items: ['tutorials/first-app', 'tutorials/screens'] },
				{ label: 'Guides', items: ['guides/install', 'guides/records', 'guides/after', 'guides/live', 'guides/look', 'guides/device', 'guides/titles', 'guides/offline', 'guides/rollout', 'guides/servers', 'guides/events', 'guides/providers', 'guides/passwords'] },
				{ label: 'References', items: ['references/cli', 'references/manifest', 'references/composition', 'references/blocks', 'references/sdk-rust', 'references/sdk-go', 'references/sdk-kotlin', 'references/sdk-web'] },
				{ label: 'Explanations', items: ['explanations/how-it-works', 'explanations/security', 'explanations/app-stores', 'explanations/limits'] },
			],
		}),
	],
});
