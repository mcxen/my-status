import { openUrl } from "nsh";
import { Link } from "nsh/base";
import { t } from "nsh/i18n";
import { FigureSlot, FigureValue } from "../shared/Figure";
import type { Place } from "../types";
import { placeLabel } from "./labels";

export function PlaceLink(props: { place: Place }) {
	return (
		<FigureSlot label={t("status.place.near")}>
			<Link
				href={`https://www.openstreetmap.org/#map=11/${props.place.latitude}/${props.place.longitude}`}
				openWith="app"
				onOpen={({ href }) => void openUrl(href)}
				class="rounded-sm hover:underline focus-visible:outline-2 focus-visible:outline-ring"
			>
				<FigureValue text={placeLabel(props.place)} />
			</Link>
		</FigureSlot>
	);
}
