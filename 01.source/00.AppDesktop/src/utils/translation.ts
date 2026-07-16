/** The original-language part of a title: text before the first "/", trimmed. */
export function originalBase(title: string): string {
  const i = title.indexOf('/')
  return (i === -1 ? title : title.slice(0, i)).trim()
}

/** Final title = "<originalBase> / <translation>". */
export function assembleTitle(currentTitle: string, translation: string): string {
  return `${originalBase(currentTitle)} / ${translation.trim()}`
}
