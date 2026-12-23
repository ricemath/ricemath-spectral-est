Plan: add NuGet metadata to the csproj, pack runtimes/<rid>/native from a staged folder.
Add csharp/tests-package (replay against the local package), nuget.yml (modelled on maven.yml), gate steps, README, a test in tests/shared_workflows.rs.
Fix the loader to also try the portable RID.
