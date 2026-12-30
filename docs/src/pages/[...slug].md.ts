// Each page as Markdown beside it, for whoever would rather have that: cloudfront/router.js gives it to a request that asks for
// text/markdown first, as agents do. /guides/records/ is also /guides/records.md.
import { getCollection, type CollectionEntry } from 'astro:content';
import config from 'virtual:starlight/user-config';
import { inMarkdown } from '../lib/languages.mjs';
import { instead } from '../lib/release.mjs';

type Page = CollectionEntry<'docs'>;
const slugs = (config.sidebar ?? []).map((group: any) => ({ label: group.label, of: group.items.map((item: any) => item.slug ?? item) as string[] }));

export async function getStaticPaths() {
	const pages = (await getCollection('docs')).filter((page) => page.id !== '404');
	return pages.map((page) => ({ params: { slug: page.id || 'index' }, props: { page, pages } }));
}

/** What a page in MDX says without the pieces that only draw: its imports, and tags with a capital letter. */
const words = (body: string) => inMarkdown(body).replace(/^import .*\n/gm, '').replace(/^\s*<\/?[A-Z][^>]*>\s*$/gm, '').replace(/\n{3,}/g, '\n\n').trim();

/** What it says at its top as long as there is no release (src/lib/release.mjs). */
const none = (page: Page) => { const it = instead(page.data.needs); return it ? `**${it.title}.** ${it.parts.map(({ says, commands }) => `${says}\n\n\`\`\`sh\n${commands}\n\`\`\`\n\n`).join('')}` : ''; };

export function GET({ props: { page, pages } }: { props: { page: Page; pages: Page[] } }) {
	const { title, description, hero } = page.data, home = !page.id || page.id === 'index';
	const of = new Map(pages.map((one) => [one.id, one]));
	const list = slugs.map(({ label, of: in_ }) => `## ${label}\n\n${in_.map((slug) => { const one = of.get(slug); return `- [${one?.data.title}](/${slug}/): ${one?.data.description}`; }).join('\n')}`).join('\n\n');
	const said = home ? `# ${title}\n\n**${hero?.title}** ${description}\n\n${list}` : `# ${title}\n\n${description}\n\n${none(page)}${words(page.body ?? '')}`;
	return new Response(`${said}\n`, { headers: { 'content-type': 'text/markdown; charset=utf-8' } });
}
