# The website, and our notes

**The website** is for people who build an application with appd, and for those who run one: `src/content/docs/`, in Astro
Starlight, laid out as the docs of axx are. They know neither our decisions nor our history, so a page names no
ADR, and its sample is a library with books and loans.

```sh
cd docs
npm ci                      # once
npm run dev                 # the site on http://localhost:4321, as it is written
npm run build               # into dist/; it fails where a link leads nowhere
npm test                    # builds it, and checks that every page can be found and is whole in each language, that a scenario shows each thing
                            # the page on security says appd does, and that nothing is loaded from anywhere else. Part of `mise run test`
npm run check:commands      # follows the tutorial and each guide word for word, from an empty folder, with a release made out of this checkout:
                            # some minutes, and what is appd's own it takes from this checkout and not from GitHub
npm run check:commands -- --in <folder> guides/records   # one guide only: some seconds, once the tutorial was followed in that folder
npm run check:commands -- --language go                  # only as whoever picked Go reads them (rust, go or kotlin; without it, one after the other)
npm run check:commands -- guides/servers                 # one of the two that start containers (guides/events is the other), which are followed only when they are named
APPD_SIMULATOR=<id of an iPhone that runs> ANDROID_SERIAL=<an emulator, as adb lists it> npm run check:commands -- tutorials/screens   # what is for the phones as well (what is for Flutter it does wherever there is one, and what is for React Native where this checkout has it)
```

| | |
|---|---|
| `src/content/docs/tutorials/`, `guides/`, `explanations/` | Written by hand. The code and the output in the tutorial and the guides are what `check:commands` ran. A guide begins where the tutorial ends, and says what changes in a file as a `diff`. Other pages show pieces of the tutorial (`src/lib/fences.mjs`) |
| `index.mdx` | The front page. It speaks of appd and names no single kind of application as what it is for. Its drawings are in `src/components/front/`, how it is laid out in `src/styles/front.css` |
| `guides/install.md` | How appd is installed. As long as `.release-please-manifest.json` names no release, every page with `needs:` at its top says how to build it instead: `src/lib/release.mjs` decides, and the first release turns it |
| `references/` | Made by `scripts/gen.mjs` out of the source: what `appd` prints about itself (`framework/cli/src/usage.txt`), the comments in `framework/engine/src/types.rs`, in the shell and in the SDKs for Rust, Go, Kotlin and the web, and what the schema of the building blocks says. Correct it there |

**Rust, Go and Kotlin.** Whoever reads picks the language of the components once, in the header or in a phone's menu, and every page shows that one: Rust, where nothing was picked or the
browser runs no scripts. No block has tabs, but for the one on the front page, and those follow it. What a page has of one language it has for all three, one after the other in this order, and it says so like this:

````md
```rust title="library/loans/src/lib.rs"      a block in Rust, Go or Kotlin is of that language, a `diff` with its `lang="go"` too, and so is a Cargo.toml.
```                                           (Kotlin that is an app's own says `app` behind the title)

```sh go                                      any other block names it
```

:::kotlin                                     words, with the blocks between them
A Kotlin project needs a `build.gradle.kts`:
:::

It is kept with :rust[`state::put`]:go[`Put`]:kotlin[`state`].      a few words in a sentence. There is no `]` in them, so no link
````

Everything else is for everybody: `component.json`, `library.yaml`, what is typed and what is printed. A heading is always the same, so "On this page", the search and a link to it hold for each. Keep a line of code to
71 characters, a tab counted as two: that is what fits beside the menu. `check:languages` (in `npm test`) fails where one of the three is missing or a heading is of one language. The pages that are in Rust only so far are in
`RUST_ONLY` in `src/lib/languages.mjs`: they show their Rust to everybody, and tell whoever picked another. To write one in all three, take it off that list, let `npm run check:languages` say what is missing, and follow it
with `check:commands`, which has a folder of its own for each language. A guide can come off only after the page it goes on from.

**How it looks** follows from the logo (`src/components/Mark.astro`, `public/favicon.svg`): its dark, its gray and its blue, flat blocks, and one thin gap between them. The colors are in
`src/styles/custom.css`, light and dark, and what is drawn is put together from the blocks in `src/lib/blocks.ts`. Blue is what comes, goes or changes, or can be pressed. The
typefaces are Instrument Sans and DM Mono, both under the Open Font License, in `src/fonts/`. `public/og.png` is what a shared link shows, with the front page's first words in it: whoever changes these
makes it again.

**Its videos** are made by running what they show: `acceptance/demos/`, `mise run video <name>` (`acceptance/README.md` says what that needs). None is in git. A page names its video at
its top (`video:`, with what it shows in words), and `src/components/Video.astro` draws it from `<name>.mp4` and `.jpg` at https://videos.appd.nimbusxr.us ([ADR 145](adrs/0145-the-videos-have-an-address-of-their-own-that-never-costs-more.md)), and its captions from `/videos/<name>.vtt` at the site's own. All three lie in a bucket of their own, so that putting the site there never removes them. Each
is 3840 by 2160, and begins with the logo: the blue cube falls into its place, and then comes the title. The logo is in the recording already, and its first picture is what a page shows before somebody presses play. Out of what
the task leaves in `acceptance/.axx/demo/<name>/`, these three are made with

```sh
mkdir -p web
ffmpeg -i <name>.mp4 -map 0:v -map 0:a -map_chapters -1 -vf fps=30 -c:v libx264 -preset slow -crf 23 -pix_fmt yuv420p -c:a aac -b:a 128k -movflags +faststart web/<name>.mp4
ffmpeg -i web/<name>.mp4 -frames:v 1 -q:v 3 web/<name>.jpg
ffmpeg -i <name>.srt web/<name>.vtt
```

and put there, by somebody who may, with

```sh
aws s3 cp web/ s3://nimbusxr-appd-videos/videos/ --recursive --exclude '*' --include '<name>.*' --cache-control 'public, max-age=600, s-maxage=86400'
aws cloudfront create-invalidation --distribution-id <the videos'> --paths '/<name>.*'
aws cloudfront create-invalidation --distribution-id <the site's> --paths '/videos/<name>.vtt'
```

Then `src/videos.json` gets something new for that name, which is what its address ends in: a browser that kept the recording before asks for this one. Out of the files, it is `cat web/<name>.* | shasum -a 256 | cut -c1-10`.

**The film** at the top of the front page is no recording of an application: it was made elsewhere, and only what was made out of it for the web is there, as `launch.mp4` (4K), `launch-small.mp4` (for narrow screens), `launch.jpg` and
`launch.vtt`. The README's picture of it is `.github/film.jpg`.

**Where it is**: https://appd.nimbusxr.us, an S3 bucket behind CloudFront ([ADR 142](adrs/0142-the-website-and-its-videos-are-two-buckets-behind-one-address.md)). `.github/workflows/docs.yml` builds it from `main` and puts it there with `scripts/deploy.sh`;
`cloudfront/router.js` is what CloudFront does with an address (the page, its Markdown for whoever asks for that, or where it moved), and `cloudfront/router_test.mjs` tries it.

**Our notes** are for those who work on appd. What a page of the site says is not said here again.

| | |
|---|---|
| [`inside.md`](inside.md) | What is where in this repository, how to run it, and how each part does what it does |
| [`adrs/`](adrs/README.md) | The decisions, one file each, in the order they were made |
| [`durable-objects.md`](durable-objects.md) | What is recommended for durable objects, what appd does of it and which test holds that, and where it does something else |
| [`on-workerd.md`](on-workerd.md) | What appd does itself although workerd has a way of its own: what goes, what waits for workerd, and what stays and why |
| [`deploying.md`](deploying.md) | How appd is put on servers, in a cloud and in a building |
| [`limitations.md`](limitations.md) | Which properties are shown and how, and the details behind [the limits](src/content/docs/explanations/limits.md) |
| [`findings.md`](findings.md) | What was learned about workerd, and what came of the twenty experiments all of this began with |
