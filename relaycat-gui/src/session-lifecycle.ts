export async function createWithCancellation<T>(
  create: () => Promise<T>,
  isOpen: () => boolean,
  close: () => Promise<unknown>,
): Promise<T | null> {
  const result = await create();
  if (isOpen()) return result;
  await close();
  return null;
}
