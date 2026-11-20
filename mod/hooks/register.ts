import type { Register } from 'claude-code'
import { spawnSync } from 'node:child_process'

const VISUAL_EXTENSIONS = new Set([
  '.tsx', '.jsx', '.html', '.css', '.scss', '.sass',
  '.vue', '.svelte', '.astro', '.mjs'
])

function isVisualFile(path: string): boolean {
  const dot = path.lastIndexOf('.')
  if (dot === -1) return false
  const ext = path.slice(dot).toLowerCase()
  return VISUAL_EXTENSIONS.has(ext)
}

function judgeContent(content: string, filePath: string): string | undefined {
  if (!content) return undefined

  try {
    const res = spawnSync('slop-guard', ['check', '--stdin', '--file-name', filePath], {
      input: content,
      encoding: 'utf-8',
      timeout: 250 // max 250ms guardrail
    })

    if (res.status === 1) {
      // Slop detected! Return the human-readable explanation
      const stderr = res.stderr ? res.stderr.trim() : 'AI slop detected by aesthetic invariants.'
      return stderr
    }
  } catch {
    // Fail-open on hook execution error so it never blocks normal workflow
    return undefined
  }

  return undefined
}

export const register: Register = on => {
  on('tool.call', async ($, e, next) => {
    let violation: string | undefined

    if (e.tool === 'Write' && isVisualFile(e.file_path)) {
      violation = judgeContent(e.content, e.file_path)
    } else if (e.tool === 'Edit' && isVisualFile(e.file_path)) {
      // For Edit, check the incoming replacement block
      violation = judgeContent(e.replacement, e.file_path)
    }

    if (violation !== undefined) {
      return { deny: `slop-guard: ${violation}` }
    }

    return next(e)
  }).catch(($, e, next) => next(e))
}
