import { colorScheme, locale, setColorScheme, Storage } from "nsh";
import { setLocale } from "nsh/i18n";
import type { Language } from "my-status-ui";
import type { Theme } from "../types";

const themes: Theme[] = ["light", "dark"];
const languages: Language[] = ["en", "zh", "ja"];

export const nextTheme = (): Theme => (colorScheme() === "dark" ? "light" : "dark");

export function nextLanguage(): Language {
	const shown = languages.findIndex((name) => locale().startsWith(name));
	return languages[(shown + 1) % languages.length];
}

export function switchTheme() {
	const theme = nextTheme();
	setColorScheme(theme);
	void Storage.setItem("theme", theme);
}

export function switchLanguage() {
	const language = nextLanguage();
	setLocale(language);
	void Storage.setItem("language", language);
}

// Until one is chosen, both follow the browser.
export async function restorePreferences() {
	const [theme, language] = await Promise.all([Storage.getItem("theme"), Storage.getItem("language")]);
	themes.filter((name) => name === theme).forEach(setColorScheme);
	languages.filter((name) => name === language).forEach(setLocale);
}
