{
  "targets": [
    {
      "target_name": "legacy_fixture",
      "sources": [
        "fixture.cc"
      ],
      "include_dirs": [
        "<!(node -e \"require('nan')\")"
      ]
    },
    {
      "target_name": "legacy_bad_abi",
      "sources": [
        "bad_abi.cc"
      ]
    }
  ]
}
