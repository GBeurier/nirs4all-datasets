"""Project service CLI limit wiring without loading credentials or starting a server."""

from pathlib import Path
from types import SimpleNamespace
from unittest.mock import Mock

import pytest

from nirs4all_datasets import project_service
from nirs4all_datasets.private_store import StoreLimits


@pytest.mark.parametrize(
    ("options", "expected"),
    [
        ([], StoreLimits()),
        (
            ["--max-file-bytes", "536870912", "--max-submission-bytes", "1073741824", "--max-manifest-bytes", "4096"],
            StoreLimits(max_file_bytes=536870912, max_submission_bytes=1073741824, max_manifest_bytes=4096),
        ),
    ],
)
def test_cli_passes_store_limits_to_application(monkeypatch: pytest.MonkeyPatch, tmp_path: Path, options: list[str], expected: StoreLimits) -> None:
    create_app = Mock()
    server = SimpleNamespace(run=Mock())
    import_module = Mock(return_value=server)
    monkeypatch.setattr(project_service, "create_app", create_app)
    monkeypatch.setattr(project_service, "import_module", import_module)

    project_service.main(["serve", "--store", str(tmp_path / "store"), "--credentials", str(tmp_path / "credentials.json"), *options])

    create_app.assert_called_once()
    assert create_app.call_args.kwargs["limits"] == expected
    import_module.assert_called_once_with("uvicorn")
    server.run.assert_called_once()


def test_cli_refuses_nonpositive_submission_limit(monkeypatch: pytest.MonkeyPatch, tmp_path: Path) -> None:
    create_app = Mock()
    monkeypatch.setattr(project_service, "create_app", create_app)

    with pytest.raises(SystemExit) as exc_info:
        project_service.main(["serve", "--store", str(tmp_path / "store"), "--credentials", str(tmp_path / "credentials.json"), "--max-submission-bytes", "0"])

    assert exc_info.value.code == 2
    create_app.assert_not_called()
