// Default artwork. A name or logo saved in site settings always wins.
const title = '白云 RustDNS'
const day = '/brand/day-v1.svg'

export function brandName(name) {
  return !name || name === 'RustDNS' ? title : name
}

export function brandLogo(logo) {
  return !logo || logo === '/favicon.svg' ? day : logo
}

export function hasWordmark(label, logo) {
  return label === title && logo === day
}
