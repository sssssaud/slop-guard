import type { Register } from 'claude-code'

const VISUAL_EXTENSIONS = new Set([
  '.tsx', '.jsx', '.html', '.css', '.scss', '.sass',
  '.vue', '.svelte', '.astro', '.mjs'
])

function isVisualFile(path: string): boolean {
  const dot = path.lastIndexOf('.')
  if (dot === -1) return false
  return VISUAL_EXTENSIONS.has(path.slice(dot).toLowerCase())
}

export const register: Register = on => {
  on('tool.call', async ($, e, next) => {
    // Write carries the whole file; Edit carries only the new text, in new_string.
    let text: string | undefined
    let path = ''
    if (e.tool === 'Write') { text = e.content; path = e.file_path }
    else if (e.tool === 'Edit') { text = e.new_string; path = e.file_path }
    if (!text || !isVisualFile(path)) return next(e)

    try {
      // Mods have no Node: the engine runs the slop-guard binary for us.
      const res = await $.process.run(
        ['slop-guard', 'check', '--stdin', '--file-name', path],
        { stdin: text, timeoutMs: 2000 }
      )
      if (res.exitCode === 1) {
        return { deny: `slop-guard: ${res.stderr.trim() || 'AI slop detected by aesthetic invariants.'}` }
      }
    } catch (err) {
      // ponytail: fail open (missing binary or timeout never blocks work); the reason goes to the debug log
      $.ui.log(`slop-guard: check skipped (${String(err)})`, { to: 'debug' })
    }
    return next(e)
  })
}
