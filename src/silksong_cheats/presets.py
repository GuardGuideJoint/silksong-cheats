"""Named sample presets. Values are examples for the write-up."""

PRESETS = {
    'Boss Order': 'Boss Order for Hollow Knight Silksong.',
    'Crest Notes': 'Hollow Knight Silksong entry called Crest Notes.',
    'Tool List': 'Hollow Knight Silksong entry called Tool List.',
}


def names():
    return list(PRESETS)


def get(name):
    return PRESETS[name]
# page-xhc2-e3f2b8
