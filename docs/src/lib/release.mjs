// Whether there is a release of appd yet: release-please writes the version of the first one into this file, and every version after it.
// All that the site says of it goes by this and nothing else, so the first release changes no page.
import released from '../../../.release-please-manifest.json' with { type: 'json' };

/** Such as "0.1.0", or null while there is none. */
export const version = released['.'] ?? null;

const REPOSITORY = {
	says: 'What this page installs is not there before the first release. Until then you build appd from its repository. You need Git and [mise](https://mise.jdx.dev), which fetches the tools it is built with. The line with `export` gives the command to the terminal it is typed in, and every other one needs it too, with the same folder:',
	commands: 'git clone https://github.com/nimbusxr/appd\ncd appd\nmise install node rust zig\nnpm install\nexport PATH="$PWD/framework/cli:$PATH"\ncd ..',
};
const IMAGE = {
	says: 'The image is built in the folder `appd`, with Docker, under the name this page gives it. The first time takes about half an hour, and longer on a small machine:',
	commands: 'mise exec node rust zig -- node framework/cli/image.mjs --tag ghcr.io/nimbusxr/appd:0.1.0 --version 0.1.0',
};
/** What a page that `needs` the command or the image says below its title as long as there is no release: a title, and parts of words and commands. */
export const instead = (needs = []) => (version || !needs.length ? null : { title: 'There is no release yet', parts: [REPOSITORY, ...(needs.includes('image') ? [IMAGE] : [])] });
