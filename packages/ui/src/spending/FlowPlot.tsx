import { Plot, Sankey, type SankeyLink } from "nsh/base/plot";
import { motion } from "../shared/motion";
import { toneFill, toneFlow } from "../shared/tones";
import type { SpendingFlows, SpendingNode } from "../types";

export function FlowPlot(props: { flows: SpendingFlows; label: string }) {
	const flowClass = ({ source, target }: SankeyLink) => {
		const tones = [props.flows.nodes[source].tone, props.flows.nodes[target].tone];
		return tones.flatMap((tone) => (tone === null ? [] : [toneFlow[tone]]))[0];
	};
	return (
		<Plot
			data={props.flows.nodes}
			accessibilityLabel={props.label}
			appearGeneration={1}
			motion={motion}
			class="ml-28 mr-24 h-56"
		>
			<Sankey
				links={props.flows.links}
				nodeWidth={6}
				nodePadding={10}
				iterations={0}
				nodeCornerRadius={2}
				nodeClass={({ tone }: SpendingNode) => (tone === null ? "fill-foreground/70" : toneFill[tone])}
				linkClass={flowClass}
				hoverDim={0.75}
				nodeLabel={({ name }: SpendingNode) => name}
				nodeLabelClass="px-2 text-xs tabular-nums text-foreground"
			/>
		</Plot>
	);
}
