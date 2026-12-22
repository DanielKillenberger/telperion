"""Which of the 200 local species grow as wild trees, and the climate of the
places where each is native: names and native regions from the World Checklist
of Vascular Plants, sightings from GBIF, climate from WorldClim 2.1. The sorting
into trees, shrubs and planted forms is the author's own.

    uv run --with numpy --with rasterio --with shapely --no-project python -I library.py MANIFEST.json REGIONS.geojson WORLDCLIM_DIR WORK_DIR

REGIONS is level3.geojson of github.com/tdwg/wgsrpd; WORLDCLIM_DIR holds tavg/ and
prec/ at ten minutes; WORK_DIR keeps the answers and gets library-cells.npz.
"""
import json, sys, time, urllib.parse, urllib.request
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import numpy as np, rasterio
from shapely import contains_xy, prepare
from shapely.geometry import shape
from shapely.ops import unary_union

MANIFEST, REGION_FILE, WORLDCLIM, WORK = map(Path, sys.argv[1:5])
NOT_TREES = """Salvia rosmarinus|Lavandula angustifolia|Salvia officinalis|Thymus vulgaris|Calluna vulgaris|Buxus sempervirens|Juniperus communis|Pinus mugo|Hamamelis virginiana|Syringa vulgaris|Hydrangea macrophylla|Rhododendron ponticum|Rhododendron indicum|Nerium oleander|Bougainvillea glabra|Callistemon citrinus|Cytisus scoparius|Ulex europaeus|Prunus spinosa|Sambucus nigra|Rosa canina|Cornus sericea|Cotinus coggygria|Berberis thunbergii|Euonymus alatus|Rhus typhina|Myrtus communis|Cistus ladanifer|Ligustrum vulgare|Buddleja davidii|Hibiscus syriacus|Gardenia jasminoides|Philadelphus coronarius|Weigela florida|Viburnum opulus|Hippophae rhamnoides|Vaccinium corymbosum|Rubus fruticosus|Camellia sinensis|Coffea arabica|Protea cynaroides|Larrea tridentata|Artemisia tridentata|Arctostaphylos manzanita|Chilopsis linearis|Corylus avellana|Wisteria sinensis|Punica granatum|Chamaerops humilis""".split('|')
PLANTED = """Forsythia × intermedia|Spiraea × vanhouttei|Prunus serrulata|Prunus subhirtella|Prunus × yedoensis|Malus domestica|Malus floribunda|Prunus dulcis|Prunus persica|Magnolia × soulangeana|Platanus × acerifolia|Salix babylonica""".split('|')
OURS = """Quercus garryana|Fagus sylvatica|Betula pendula|Acer palmatum|Pinus sylvestris|Picea abies|Phoenix dactylifera""".split('|')
WCVP = 'f382f0ce-323a-4091-bb9f-add557f3a9a2'


def get(path, **query):
    url = f'https://api.gbif.org/v1/{path}?{urllib.parse.urlencode(query)}'
    for attempt in range(5):
        try:
            ask = urllib.request.Request(url, headers={'User-Agent': 'range-check/1.0'})
            with urllib.request.urlopen(ask, timeout=60) as r:
                return json.load(r)
        except Exception as e:
            why = e
            time.sleep(2 + 3 * attempt)
    raise RuntimeError(f'{url}: {why}')


def fetch(name):
    keep = WORK / 'gbif' / f'{name.replace(" ", "_")}.json'
    if keep.exists():
        return json.loads(keep.read_text())
    out = {'name': name, 'regions': [], 'points': [], 'why': ''}
    found = get('species', datasetKey=WCVP, name=name, limit=20)['results']
    taken = [f for f in found if f['taxonomicStatus'] == 'ACCEPTED']
    if not taken:
        linked = [f['acceptedKey'] for f in found if f.get('acceptedKey')]
        taken = [get(f'species/{linked[0]}')] if linked else []
    if not taken:
        out['why'] = 'not in the checklist'
    else:
        areas = get(f'species/{taken[0]["key"]}/distributions', limit=500)['results']
        out['regions'] = [a['locationId'].split(':')[1][:3].upper() for a in areas
                          if a.get('locationId') and a.get('establishmentMeans') in (None, 'NATIVE')]
        key = get('species/match', name=name)['usageKey']
        shapes = [REGIONS[r] for r in out['regions'] if r in REGIONS]
        if shapes:
            w, s, e, n = unary_union(shapes).bounds
            s, n, w, e = max(s, -90), min(n, 90), max(w, -180), min(e, 180)
            # Twelve tiles of the native regions' box, so that no one country's records rule.
            for r in range(4):
                for c in range(3):
                    lat = s + (n - s) * r / 4, s + (n - s) * (r + 1) / 4
                    lon = w + (e - w) * c / 3, w + (e - w) * (c + 1) / 3
                    seen = get('occurrence/search', limit=300, taxonKey=key, hasCoordinate='true', hasGeospatialIssue='false',
                               decimalLatitude=f'{lat[0]:.2f},{lat[1]:.2f}', decimalLongitude=f'{lon[0]:.2f},{lon[1]:.2f}')
                    out['points'] += [[o['decimalLongitude'], o['decimalLatitude']] for o in seen['results']]
        else:
            out['why'] = 'no native region'
    keep.write_text(json.dumps(out))
    return out


REGIONS = {}
for f in json.load(open(REGION_FILE))['features']:
    REGIONS[f['properties']['LEVEL3_COD']] = shape(f['geometry']).buffer(0)
T = np.stack([rasterio.open(WORLDCLIM / f'tavg/wc2.1_10m_tavg_{m:02d}.tif').read(1) for m in range(1, 13)])
P = np.stack([rasterio.open(WORLDCLIM / f'prec/wc2.1_10m_prec_{m:02d}.tif').read(1) for m in range(1, 13)]).astype(float)


CELLS = {}


def climate(found):
    shapes = [REGIONS[r] for r in found['regions'] if r in REGIONS]
    if not shapes or not found['points']:
        return None
    home = unary_union(shapes).buffer(0.1)
    prepare(home)
    at = np.array(found['points'])
    at = at[contains_xy(home, at[:, 0], at[:, 1])]
    col = ((at[:, 0] + 180) * 6).astype(int).clip(0, 2159)
    row = ((90 - at[:, 1]) * 6).astype(int).clip(0, 1079)
    cells = np.unique(np.stack([row, col], 1), axis=0)
    t, p = T[:, cells[:, 0], cells[:, 1]], P[:, cells[:, 0], cells[:, 1]]
    land = (t[0] > -100) & (p[0] >= 0)
    t, p = t[:, land], p[:, land]
    if t.shape[1] < 5:
        return None
    CELLS[found['name']] = np.stack([t.min(0), t.max(0), p.sum(0)])
    q = lambda v: [round(float(x), 1) for x in np.percentile(v, [5, 50, 95])]
    return dict(cells=int(t.shape[1]), coldest=q(t.min(0)), warmest=q(t.max(0)), rain=q(p.sum(0)))


names = [x['scientific_name'] for x in json.load(open(MANIFEST))]
for n in NOT_TREES + PLANTED + OURS:
    assert n in names, n
wild = [n for n in dict.fromkeys(names) if n not in NOT_TREES + PLANTED + OURS]
print(len(names), 'entries,', len(set(names)), 'names;', len(NOT_TREES), 'not trees,', len(PLANTED), 'only planted,', len(OURS), 'ours,', len(wild), 'other wild trees', flush=True)
(WORK / 'gbif').mkdir(parents=True, exist_ok=True)
with ThreadPoolExecutor(4) as pool:
    found = list(pool.map(fetch, wild))
for f in found:
    said = climate(f) or f['why'] or f'too few sightings ({len(f["points"])} fetched)'
    print(f['name'], len(f['regions']), len(f['points']), said)
np.savez(WORK / 'library-cells.npz', **CELLS)
