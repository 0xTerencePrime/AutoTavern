"""Named, versioned numeric mechanism state (no implicit padding or truncation)."""
import json

import numpy as np

from taverngym import _core


def observation_schema():
    """Static-card columns and ragged table columns, enums, versions and byte order.

    Detailed values are exact int64 quantities. Policies choose normalization and
    padding; a table's row order and local node references must be preserved.
    """
    return json.loads(_core.observation_schema_json())


def decode_numeric_tables(raw):
    """Decode one seat's native (name, columns, bytes) table list into arrays."""
    return {
        name: np.frombuffer(blob, dtype="<i8").reshape(-1, columns).copy()
        for name, columns, blob in raw
    }
