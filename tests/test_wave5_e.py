"""Small synthetic interlaboratory and dye fixtures."""

from zipfile import ZipFile

import numpy as np
import pandas as pd
import pytest

from nirs4all_datasets.public_pull import wave5_e as reader


def test_native_join_preserves_masks_and_replica_groups(tmp_path):
    archive = tmp_path / "test.zip"
    table = tmp_path / "test.csv"
    with ZipFile(archive, "w") as z:
        for j, r in enumerate(("a", "b")):
            z.writestr(f"Dataset/P01_sAu_785_C1_2_{r}.txt", f"500 {j}\n400 {j + 1}\n")
    table.write_text(
        "labcode,substrate,laser,method,sample,type,conc,batch,replica,400,403\n"
        "P01,sAu,785,sAu@785,C1,train,0.2,2,b,NA,4\n"
        "P01,sAu,785,sAu@785,C1,train,0.2,2,a,1,3\n"
    )
    native, common = reader.read([archive, table], "adenine_interlab")
    assert native[3].sample_id.nunique() == 1
    assert native[1].tolist() == [[1, 2], [0, 1]]
    assert native[2].tolist() == [500, 400]
    assert np.isnan(common[1][0, 0])
    table.write_text(table.read_text().replace("sAu@785", "sAg@532"))
    with pytest.raises(ValueError, match="Laser"):
        reader.read([archive, table], "adenine_interlab")


def test_burial_copy_requires_signal_agreement(tmp_path):
    p = tmp_path / "buried.csv"
    p.write_text(
        "Label,Week,Color,Soil,400,410\nscan,Week3,A,X,1,2\nscan - Copy,Week3,A,X,1,2\n"
    )
    (block,) = reader.read([p], "hair_burial")
    assert len(block[1]) == 1
    p.write_text(p.read_text()[:-2] + "8\n")
    with pytest.raises(ValueError, match="duplicate"):
        reader.read([p], "hair_burial")


def test_locust_reordering_and_missing_individual(tmp_path):
    paths = [tmp_path / f"{i}.csv" for i in range(4)]
    for j, path in enumerate(paths):
        cols = {
            "Label": [f"sample_{j // 2}_{k}" for k in range(25)],
            "Sample": f"L{j // 2}",
        }
        if j < 2:
            cols.update(Sex="F", Env="I", Age="last")
        else:
            cols.update(
                Cond="I→C",
                **{"Rep" if j == 2 else "Env": "C"},
                ED="Class 1",
                ED1="A",
                ED2="A",
            )
        d = pd.DataFrame({**cols, "1000": np.arange(25), "1001": np.arange(25) + 1})
        d.iloc[:: -1 if j % 2 else 1].to_csv(path, index=False)
    blocks = reader.read(paths, "locust_hemolymph")
    np.testing.assert_array_equal(blocks[0][1], blocks[1][1])
    paths[1].write_text(paths[1].read_text().replace("sample_0_1,", "unknown,"))
    with pytest.raises(ValueError, match="Processed keys"):
        reader.read(paths, "locust_hemolymph")
