const BUCKET_SECONDS = 0.5;

export function filmstripSampleTime(time: number, start: number, end: number) {
	const bucket = Math.round(time / BUCKET_SECONDS) * BUCKET_SECONDS;
	if (bucket >= start && bucket < end) return bucket;
	return time >= start && time < end ? time : (start + end) / 2;
}
