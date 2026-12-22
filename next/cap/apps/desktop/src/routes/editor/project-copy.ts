export async function savePortableCopy(options: {
	flush: () => Promise<void>;
	pickDestination: () => Promise<string | null>;
	copy: (destination: string) => Promise<string>;
	open: (path: string) => Promise<unknown>;
	onSaved: (path: string) => void;
}) {
	const destination = await options.pickDestination();
	if (!destination) return null;
	await options.flush();
	const path = await options.copy(destination).catch((error: unknown) => {
		if (error === "PORTABLE_COPY_CANCELLED") return null;
		throw error;
	});
	if (path === null) return null;
	options.onSaved(path);
	await options.open(path);
	return path;
}
