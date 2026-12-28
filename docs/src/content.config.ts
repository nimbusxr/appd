import { defineCollection } from 'astro:content';
import { docsLoader } from '@astrojs/starlight/loaders';
import { docsSchema } from '@astrojs/starlight/schema';
import { z } from 'astro/zod';

// The pages `npm run gen` makes are in references/_gen/ (not kept in git). Each says with `slug` where it
// is found: references/_gen/cli.md is /references/cli/.
// A page that has a video names it at its top, and it stands below the title (src/components/Video.astro).
const video = z.object({ name: z.string(), title: z.string(), shows: z.string() }).strict();
// And what it has installed: as long as there is no release of appd, it says at its top how to do without (src/lib/release.mjs).
const needs = z.array(z.enum(['command', 'image']));
export const collections = { docs: defineCollection({ loader: docsLoader(), schema: docsSchema({ extend: z.object({ video: video.optional(), needs: needs.optional() }) }) }) };
