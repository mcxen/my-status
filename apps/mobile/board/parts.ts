import {
	type Balance,
	dayLabel,
	healthSeries,
	latestReading,
	missing,
	moneyLabel,
	type Quotas,
	type Section,
	songLabel,
	type Spending,
	type Status,
} from "my-status-ui";
import { t } from "nsh/i18n";
import type { PageParts } from "../types";

/** What a visitor reads in a section now, on one line. */
export function partLabel(section: Section, parts: PageParts): string {
	const { status, map, health, purchases, quotas, balance } = parts;
	switch (section) {
		case "presence":
			return status === null ? missing : presenceLabel(status);
		case "place":
			return map === null || map.city === null ? missing : map.city.name;
		case "health":
			return health === null
				? missing
				: healthSeries(health)
						.map(
							({ kind, days }) => `${t(`status.health.${kind.metric}`)} ${latestReading(kind, days).value}`,
						)
						// A line breaks between two readings and not inside one.
						.map((reading) => reading.replaceAll(" ", "\u00a0"))
						.join(" · ");
		case "spending":
			return purchases === null ? missing : purchaseLabel(purchases);
		case "quotas":
			return quotas === null ? missing : quotaLabel(quotas);
		case "balance":
			return balance === null ? missing : balanceLabel(balance);
	}
}

function presenceLabel({ presence }: Status): string {
	if (presence === null || presence.projection === null) return t("status.presence.away");
	const { application, media } = presence.projection;
	return [
		application === null ? t("status.presence.using") : application.displayName,
		...(media === null ? [] : [songLabel(media)]),
	].join(" · ");
}

function purchaseLabel({ date, days }: Spending): string {
	const count = days
		.filter((day) => day.date === date)
		.flatMap(({ categories }) => categories)
		.reduce((sum, category) => sum + category.count, 0);
	return `${dayLabel(date)} ${t("status.spending.count", { count })}`;
}

function quotaLabel({ opencodeGo, commandCode }: Quotas): string {
	const least = [
		{ name: "OpenCode Go", quotas: opencodeGo },
		{ name: "Command Code", quotas: commandCode },
	].flatMap(({ name, quotas }) =>
		quotas === null || quotas.length === 0
			? []
			: [`${name} ${Math.min(...quotas.map(({ percentLeft }) => percentLeft))}%`],
	);
	return least.length === 0 ? missing : least.join(" · ");
}

const balanceLabel = (balances: Balance[]) =>
	["DeepSeek", ...balances.map(({ amount, currency }) => moneyLabel(amount, currency))].join(" ");
