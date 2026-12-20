"""Check that the manifest, object types, and lexicon load as written."""

from __future__ import annotations

import pathlib

import pytest
import yaml

PKG_ROOT = pathlib.Path(__file__).resolve().parent.parent / "spec_objects_architecture"
MANIFEST_PATH = PKG_ROOT / "manifest.yaml"


def test_manifest_loads() -> None:
    manifest = yaml.safe_load(MANIFEST_PATH.read_text())
    assert manifest["manifest_version"] == "1.0.0"
    assert manifest["name"] == "spec-objects-architecture"
    assert manifest["version"]
    assert isinstance(manifest.get("object_types", []), list)


@pytest.mark.parametrize(
    ("term", "definition"),
    [
        ("operation", "a named, invokable unit of behavior (e.g. a CRUD operation)"),
        ("handler", "code that processes a request, event, or signal"),
        ("stream", "an ordered, possibly unbounded sequence of items"),
        ("module", "a packaged, reusable unit of functionality"),
        ("object", "a typed, identifiable data instance"),
        ("artifact", "a produced, versioned output"),
        ("document", "an authored, structured file"),
        ("path", "a code path, file path, or route path"),
    ],
)
def test_lexicon_preserves_definitions_with_commas(term: str, definition: str) -> None:
    """Parse each comma-containing definition as a single complete scalar."""
    lexicon = yaml.safe_load(MANIFEST_PATH.read_text())["lexicon"]
    assert lexicon[term] == {"definition": definition}


def _object_types():
    return yaml.safe_load(MANIFEST_PATH.read_text()).get("object_types", [])


@pytest.mark.trace("TC-021")
@pytest.mark.parametrize("ot", _object_types(), ids=lambda ot: ot["name"])
def test_object_type_has_name_and_data_schema(ot: dict) -> None:
    assert isinstance(ot["name"], str) and len(ot["name"]) > 0
    assert "data_schema" in ot
    assert isinstance(ot["data_schema"], dict)


@pytest.mark.trace("TC-020")
def test_no_duplicate_object_type_names() -> None:
    names = [ot["name"] for ot in _object_types()]
    assert len(names) == len(set(names)), f"duplicate names: {names}"
