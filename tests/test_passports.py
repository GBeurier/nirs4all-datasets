"""Private documentary joins never change scientific catalog entries."""
import json

import pytest
from typer.testing import CliRunner

from nirs4all_datasets.cli import app
from nirs4all_datasets.passports import PassportCatalog


def test_private_passport_identifiers_and_edition_refusals(tmp_path):
    abc = tmp_path / "integration/abc"
    review = abc.parent / "passport_review"
    abc.mkdir(parents=True)
    review.mkdir()
    fields = "dataset_id;ID;version;status;review_status"
    row = "example;S0002;v1;new_dec26;machine_draft"
    registry = abc / "registry.csv"
    registry.write_text(f"{fields};catalog_id;blocks;name\n{row};leaf;1;Fresh leaves\n", encoding="utf-8-sig")
    (abc / "blocks.csv").write_text("ID;source;n;p\nS0002;X;2;3\n")
    (abc / "targets.csv").write_text("ID;variable;grain\nS0002;N;composite\n")
    passports = review / "passports.csv"
    (review / "books").mkdir()
    (review / "books/volume_001.md").write_text("## p0001\nFirst\n## p0002\nSecond\n")
    passports.write_text(f"{fields};book;anchor\n{row};books/volume_001.md;p0001\n")
    catalog = PassportCatalog(tmp_path)
    assert catalog.lookup("S0002") == catalog.lookup("leaf") == catalog.lookup("example")
    assert catalog.markdown("leaf") == "## p0001\nFirst\n"
    assert catalog.search("leaves")[0]["ID"] == "S0002"
    assert catalog.lookup("s0002")["references"][0]["grain"] == "composite"
    result = CliRunner().invoke(app, ["passport", "leaf", "--root", str(tmp_path)])
    assert result.exit_code == 0 and json.loads(result.output)["blocks"][0]["p"] == "3"
    passports.write_text(f"{fields}\n{row}\n{row}\n")
    with pytest.raises(ValueError, match="duplicate"):
        PassportCatalog(tmp_path)
    passports.write_text(f"{fields}\n{row.replace('v1', 'v2')}\n")
    with pytest.raises(ValueError, match="edition"):
        PassportCatalog(tmp_path)
