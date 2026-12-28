// Slice-2 Task 3: web shell + inline-template serialization.
//
// emitHtml: the web package's index.html shell — mount point, ONE
// `text/omnilet-template` script block PER PAGE (delivery seam (a): the spec §2
// frozen file list has no per-page template file, templates ride the shell),
// then the runtime + main entry script tags.
//
// emitPageTemplate: renders ONE page's rewritten OutNode tree to the block
// CONTENT — same render shape as wxml.ts (always-paired tags, attrs in the
// rewrite-ordered list, children inline, text verbatim) minus any wechat-isms:
// tags are already web-table real tags (view->div done at rewrite), `{{expr}}`
// interpolation passes through verbatim (the runtime expr-evaluator owns it).
import type { OutNode } from '../rewrite'

export function emitHtml(
  pages: readonly { name: string; template?: string; css?: boolean }[],
  opts: { title: string },
): string {
  const blocks = pages
    .map((p) => `<script type="text/omnilet-template" data-page="${p.name}">\n${p.template ?? emitPageTemplate(p.name, [])}\n</script>`)
  // entry chain: runtime (the require-shimmed bundle) -> per-page CJS entry ->
  // main (createApp/onLaunch registration). Page css rides a per-page link.
  const pageScripts = pages.map((p) => `<script src="./${p.name}.js"></script>`)
  const cssLinks = pages.filter((p) => p.css).map((p) => `<link rel="stylesheet" href="./${p.name}.css">`)
  return [
    '<!DOCTYPE html>',
    '<html>',
    '<head>',
    `<title>${escAttr(opts.title)}</title>`,
    // Base presentation reset shared by every web package. It aligns browser
    // defaults with the HMI host contract: zero body margin, border-box sizing
    // (HMI width/height include padding+border), left-aligned unstyled controls,
    // and the bundled-font family so Web and HMI render the same geometry.
    '<style>html, body { margin: 0; padding: 0; width: 100%; height: 100%; overflow: hidden; background: #fff; } *, *::before, *::after { box-sizing: border-box; } body { font-family: "Noto Sans CJK SC", "Noto Sans", sans-serif; line-height: 1.3; } #app { width: 100%; height: 100%; } button, input { font: inherit; line-height: 1; margin: 0; border: 0; padding: 0; background: transparent; color: inherit; text-align: left; outline: none; appearance: none; -webkit-appearance: none; }</style>',
    ...cssLinks,
    '</head>',
    '<body>',
    '<div id="app"></div>',
    ...blocks,
    '<script src="./omnilet-runtime.js"></script>',
    ...pageScripts,
    '<script src="./main.js"></script>',
    '</body>',
    '</html>',
    '',
  ].join('\n')
}

// T4 note: compileProject passes each page's emitted tree through here and
// feeds the result into the matching block; the shell above keeps a placeholder
// empty-block body so the emitter stays total for the zero-page edge.
export function emitPageTemplate(pageName: string, outAst: readonly OutNode[]): string {
  void pageName
  return `${outAst.map(render).join('')}\n`
}

function render(node: OutNode): string {
  switch (node.kind) {
    case 'el': {
      const attrs = node.attrs.map((a) => ` ${a.k}="${escAttr(a.v)}"`).join('')
      const kids = node.children.map(render).join('')
      return `<${node.tag}${attrs}>${kids}</${node.tag}>`
    }
    case 'text':
      return node.value
    case 'interp':
      return `{{${node.raw}}}`
  }
}

/** Keep `"` out of attribute values (same rule as wxml.ts). */
function escAttr(v: string): string {
  return v.replace(/"/g, '&quot;')
}
