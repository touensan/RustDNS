function normalizeBinding(value) {
  if (typeof value === 'string') {
    return { name: value }
  }
  return value || {}
}

function resolveTarget(el) {
  if (!el) {
    return null
  }
  if (el.tagName === 'INPUT' || el.tagName === 'TEXTAREA') {
    return el
  }
  return el.querySelector('input, textarea')
}

function applyAttrs(el, binding) {
  const target = resolveTarget(el)
  if (!target) {
    return
  }
  const config = normalizeBinding(binding.value)
  const attrs = {
    name: config.name || target.getAttribute('name') || 'dnsr1-input',
    autocomplete: config.autocomplete || 'off',
    autocapitalize: 'none',
    autocorrect: 'off',
    spellcheck: 'false'
  }
  if (config.ignore !== false) {
    attrs['data-lpignore'] = 'true'
    attrs['data-1p-ignore'] = 'true'
    attrs['data-bwignore'] = 'true'
  }
  Object.keys(attrs).forEach(key => {
    target.setAttribute(key, attrs[key])
  })
}

function deferApply(el, binding) {
  setTimeout(() => applyAttrs(el, binding), 0)
}

export default {
  inserted(el, binding) {
    deferApply(el, binding)
  },
  componentUpdated(el, binding) {
    deferApply(el, binding)
  }
}
