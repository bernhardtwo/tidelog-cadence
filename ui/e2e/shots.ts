export function shotPath(group: string, name: string, scheme: string): string {
  const folder = process.env["SCREENS_OUT"];
  return folder === undefined || folder === ""
    ? `../qa/${group}/${name}-${scheme}.png`
    : `../qa/${folder}/${group}-${name}-${scheme}.png`;
}
