Plan: add NuGet metadata to the csproj, pack runtimes/<rid>/native from a staged folder.
Add csharp/tests-package (replay against the local package), nuget.yml (modelled on maven.yml), gate steps, README, a test in tests/shared_workflows.rs.
Fix the loader to also try the portable RID.
- 2026-12-23T18:35:56Z launcher: no commit for 62 s; 277 s elapsed. Files changed so far: .github/workflows/nuget.yml, CHANGELOG.md, csharp/README.md, csharp/src/RiceMath.SpectralEst.csproj, csharp/src/Support.cs, csharp/tests-package/Tests.Package.csproj, docs/worker-notes/demand-9a84b8ebd8bb4d3b9bbcb84a26a91b6d.md, tests/shared_workflows.rs, tools/gate.sh.
