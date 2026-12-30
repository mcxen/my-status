import { cp, glob, readFile, rm, writeFile } from "node:fs/promises";
import type { Page } from "./types.ts";

const OUTPUT = "dist/Pleasure1234";
const ORIGIN = "https://my-status.imsalt.workers.dev";

const pages: Page[] = [
	{
		file: "index.html",
		path: "/",
		title: "Pleasure1234's status",
		description:
			"What I am doing now: the app and song on my Mac, roughly where I am, my sleep, steps and exercise, and what I bought.",
		indexed: true,
	},
	{
		file: "about.html",
		path: "/about",
		title: "About Pleasure1234's status",
		description: "Where the data on my status page comes from, and what it never shows.",
		indexed: true,
	},
	{
		file: "settings.html",
		path: "/settings",
		title: "Settings",
		description: "What the page shows, for its owner.",
		indexed: false,
	},
];

// Link previews and most crawlers read only the HTML, before the app has drawn anything.
function pageHead({ path, title, description, indexed }: Page): string {
	const url = ORIGIN + path;
	const page = { "@context": "https://schema.org", "@type": "WebPage", name: title, description, url };
	if (!indexed) return `<title>${title}</title>\n<meta name="robots" content="noindex">`;
	return [
		`<title>${title}</title>`,
		`<meta name="description" content="${description}">`,
		`<link rel="canonical" href="${url}">`,
		`<meta property="og:type" content="website">`,
		`<meta property="og:site_name" content="Pleasure1234's status">`,
		`<meta property="og:title" content="${title}">`,
		`<meta property="og:description" content="${description}">`,
		`<meta property="og:url" content="${url}">`,
		`<meta property="og:image" content="${ORIGIN}/og.png">`,
		`<meta property="og:image:width" content="1200">`,
		`<meta property="og:image:height" content="630">`,
		`<meta name="twitter:card" content="summary_large_image">`,
		`<script type="application/ld+json">${JSON.stringify(page)}</script>`,
	].join("\n");
}

function filled(html: string, from: RegExp, to: string): string {
	if (!from.test(html)) throw new Error(`The packaged page has no ${from}`);
	return html.replace(from, () => to);
}

await cp("public", OUTPUT, { recursive: true });
// Cloudflare compresses what it serves.
for await (const file of glob(`${OUTPUT}/**/*.{br,gz}`)) await rm(file);

const packaged = await readFile(`${OUTPUT}/index.html`, "utf8");
for (const page of pages) {
	const text = `<noscript><h1>${page.title}</h1><p>${page.description}</p><p><a href="/llms.txt">The data as JSON</a></p></noscript>`;
	const html = filled(packaged, /<title>.*<\/title>/, pageHead(page));
	await writeFile(`${OUTPUT}/${page.file}`, filled(html, /<noscript>.*<\/noscript>/, text));
}

const missing = `<title>Page not found</title>\n<meta name="robots" content="noindex">`;
await writeFile(`${OUTPUT}/404.html`, filled(packaged, /<title>.*<\/title>/, missing));
