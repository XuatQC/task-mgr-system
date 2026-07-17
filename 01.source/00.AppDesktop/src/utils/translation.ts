/** The original-language part of a title: text before the first "/", trimmed. */
export function originalBase(title: string): string {
  const i = title.indexOf('/')
  return (i === -1 ? title : title.slice(0, i)).trim()
}

/** Final title = "<originalBase> / <translation>". */
export function assembleTitle(currentTitle: string, translation: string): string {
  return `${originalBase(currentTitle)} / ${translation.trim()}`
}

/**
 * The source-language part of a description. Bilingual Backlog descriptions put
 * the original above a line that is exactly "==" and the existing translation
 * below it. Translating only the part above that line avoids re-translating text
 * that is already in the target language (a big latency win on long issues).
 * Returns the whole description trimmed when there is no "==" separator line.
 */
export function descriptionSource(desc: string): string {
  const lines = desc.split('\n')
  const sep = lines.findIndex((l) => l.trim() === '==')
  return (sep === -1 ? desc : lines.slice(0, sep).join('\n')).trim()
}
