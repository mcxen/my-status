/** A resource is undefined until its first answer. */
export const known = <Answer>(answer: Answer | undefined): Answer | null =>
	answer === undefined ? null : answer;
