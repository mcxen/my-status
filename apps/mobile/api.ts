import type { Notice, Section } from "my-status-ui";
import { PhoneSync } from "phone-sync";

export async function read<Answer>(path: string): Promise<Answer> {
	return JSON.parse(await PhoneSync.read(path));
}

export const write = (path: string, body: Section[] | Notice | null) =>
	PhoneSync.write(path, JSON.stringify(body));

/** A resource is undefined until its first answer. */
export const known = <Answer>(answer: Answer | undefined): Answer | null =>
	answer === undefined ? null : answer;
