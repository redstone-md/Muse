async (spec) => {
  const out = [];
  let bookmark = null;
  const headers = {
    'Accept': 'application/json',
    'X-Requested-With': 'XMLHttpRequest',
    'X-Pinterest-PWS-Handler': 'www/search/[scope].js',
  };
  for (let page = 0; page < spec.pages && out.length < spec.limit; page++) {
    const options = { query: spec.query, scope: 'pins', page_size: 25, bookmarks: bookmark ? [bookmark] : [] };
    const url = '/resource/BaseSearchResource/get/?source_url=' + encodeURIComponent('/search/pins/?q=' + spec.query)
      + '&data=' + encodeURIComponent(JSON.stringify({ options, context: {} }));
    const res = await fetch(url, { headers, credentials: 'include' });
    if (!res.ok) break;
    const body = (await res.json()).resource_response || {};
    for (const pin of body.data?.results || []) {
      if (pin.is_promoted || (pin.type && pin.type !== 'pin')) continue;
      const images = pin.images || {};
      const full = images.orig || images['736x'];
      const thumb = images['474x'] || images['236x'] || full;
      if (!full) continue;
      out.push({
        page_url: `https://www.pinterest.com/pin/${pin.id}/`,
        image_url: full.url,
        thumb_url: thumb.url,
        title: (pin.grid_title || pin.title || pin.seo_alt_text || pin.description || '').replace(/\s+/g, ' ').trim().slice(0, 160),
        author: pin.pinner?.username || null,
      });
    }
    bookmark = body.bookmark;
    if (!bookmark || bookmark === '-end-') break;
  }
  return JSON.stringify(out.slice(0, spec.limit));
}
