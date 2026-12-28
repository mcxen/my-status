import { type JSX, openUrl, signal, UrlScheme } from "nsh";
import { Link } from "nsh/base";
import { Hint } from "my-status-ui";

const pathOf = (url: string | null) => new URL(String(url), "https://app.invalid/").pathname;

export const path = signal(pathOf(UrlScheme.url()));

UrlScheme.on("change", ({ url }) => path.set(pathOf(url)));

export const focusClass = "focus-visible:outline-2 focus-visible:outline-ring";

export function PageLink(props: {
	href: string;
	label: string | null;
	class: string;
	children: JSX.Element;
}) {
	const open = (href: string) => {
		UrlScheme.setUrl(href, { history: "push" });
		path.set(href);
	};
	return (
		<Link
			href={props.href}
			openWith="app"
			accessibilityLabel={props.label}
			tooltip={props.label === null ? null : <Hint text={props.label} />}
			onOpen={({ href }) => open(href)}
			class={`${focusClass} ${props.class}`}
		>
			{props.children}
		</Link>
	);
}

export function SignInLink(props: { label: string | null; class: string; children: JSX.Element }) {
	return (
		<Link
			href="/auth/sign-in"
			openWith="app"
			accessibilityLabel={props.label}
			tooltip={props.label === null ? null : <Hint text={props.label} />}
			onOpen={({ href }) => void openUrl(String(new URL(href, String(UrlScheme.url()))))}
			class={`${focusClass} ${props.class}`}
		>
			{props.children}
		</Link>
	);
}
