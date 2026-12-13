# "Windows protected your PC" (SmartScreen) and code signing

**中文摘要**：下載時出現「Windows 已保護您的電腦」是 **Microsoft Defender SmartScreen 的信譽檢查**，不是病毒偵測。從網路下載、**沒有數位簽章**、而且**下載次數還不多**的新程式都會被攔下來。要讓它消失，只能替 exe 加上受信任的程式碼簽章（並累積信譽），或改用不經過瀏覽器下載的安裝方式。本專案已經把能自動化的部分都做好（見下方「專案已處理」），剩下的是**需要你本人申請帳號或憑證**的步驟。

---

## Why the warning appears

When a file is downloaded with a browser, Windows tags it with the *Mark of the Web*. When you run it,
SmartScreen looks up the file's **reputation**:

- An **unsigned** exe has reputation only for that exact file hash. Every new release starts at zero, so
  early downloaders see the blue "Windows protected your PC" dialog until enough people have run it.
- A **signed** exe builds reputation for the *publisher certificate*, so later releases inherit it.
  Since 2024, EV certificates no longer skip this step; reputation is earned for every certificate.

Nothing in the program itself triggers the warning, and it does not mean any malware was found.

## What this project already does

| Measure | Effect |
| --- | --- |
| **`install.ps1`** (recommended install) | Downloads with PowerShell, checks the SHA-256 against the release's `SHA256SUMS.txt`, and calls `Unblock-File`, so **no SmartScreen prompt**. |
| **Scoop bucket** (`bucket/desktop-organizer.json`) | `scoop install` downloads without the Mark of the Web, so **no prompt**. The release workflow updates the manifest automatically. |
| **Version information and manifest** embedded in the exe | Publisher, product name, version and description show in Properties and in prompts, and the app asks for normal (non-admin) rights. Antivirus heuristics treat files without them with more suspicion. |
| **No packer / obfuscation** | Packed executables (UPX and the like) are a common false-positive trigger. |
| **`SHA256SUMS.txt`** with every release | Anyone can check that a download is byte-for-byte the published build. |
| **Build provenance attestation** | Each release exe and zip is attested by GitHub Actions. Verify with `gh attestation verify DesktopOrganizer.exe --repo Weileill/desktoporganizer`. This proves the file was built from this repository by its workflow. |
| **Signing step ready in the release workflow** | Switches on as soon as signing credentials are configured (below). No code change needed. |

## Removing the warning for direct downloads: sign the exe

All options need the **maintainer** to apply in person (identity checks, sometimes fees), so they cannot be
done from the repository alone.

### Option A: SignPath Foundation (free for open source)

[SignPath Foundation](https://signpath.org/) signs qualifying open-source projects for free with its own
certificate. Requirements include an OSI license (MIT is fine), a public repository and builds that run on
GitHub-hosted runners, all of which this project meets.

1. Apply at <https://signpath.org/apply>.
2. Once accepted, follow their GitHub integration guide
   ([docs](https://docs.signpath.io/trusted-build-systems/github)). The signing step uploads the built exe
   as a workflow artifact and submits it with `signpath/github-action-submit-signing-request`; add it to
   `.github/workflows/release.yml` after the *Build* step, using the organization, project and policy slugs
   they give you.

### Option B: Azure Artifact Signing (formerly Trusted Signing)

Microsoft's managed signing service, about USD 10 per month. Individual developers can use it in the
countries Microsoft currently supports (check the
[eligibility FAQ](https://learn.microsoft.com/azure/artifact-signing/faq)).

1. Create an Artifact Signing account and an identity validation, then a **Public Trust** certificate
   profile ([quickstart](https://learn.microsoft.com/azure/artifact-signing/quickstart)).
2. Create an app registration (service principal) and give it the
   *Artifact Signing Certificate Profile Signer* role on the account.
3. In the GitHub repository, **Settings → Secrets and variables → Actions**, add:

   | Kind | Name | Value |
   | --- | --- | --- |
   | Variable | `AZURE_SIGNING_ENDPOINT` | Your region's endpoint, e.g. `https://eus.codesigning.azure.net/` |
   | Variable | `AZURE_SIGNING_ACCOUNT` | Signing account name |
   | Variable | `AZURE_CERT_PROFILE` | Certificate profile name |
   | Secret | `AZURE_TENANT_ID` | Directory (tenant) ID |
   | Secret | `AZURE_CLIENT_ID` | App registration's client ID |
   | Secret | `AZURE_CLIENT_SECRET` | App registration's client secret |

The next tagged release is signed automatically by the *Sign (optional)* step
([azure/artifact-signing-action](https://github.com/Azure/artifact-signing-action)).

### Option C: a commercial code-signing certificate

An OV certificate from a certificate authority (roughly USD 200–400 per year). Since 2023 the private key
must live on a hardware token or a cloud HSM, so signing in CI needs the CA's cloud signing service
(for example DigiCert KeyLocker or SSL.com eSigner) instead of a `.pfx` file. Reputation still has to be
built up after the first signed releases.

### Option D: Microsoft Store / winget

- **Microsoft Store**: apps installed from the Store never show the SmartScreen prompt. Publishing needs a
  Partner Center developer account (free for individuals) and an MSIX or MSI package.
- **winget**: `winget install` downloads without the Mark of the Web. Submitting a manifest to
  [microsoft/winget-pkgs](https://github.com/microsoft/winget-pkgs) is done with
  `wingetcreate new <url of DesktopOrganizer-vX.Y.Z.zip>` and needs a GitHub pull request from the
  maintainer. Unsigned packages are accepted but are scanned more strictly.

## If an antivirus flags the file

Submit it as a false positive. For Microsoft Defender use the
[WDSI submission portal](https://www.microsoft.com/wdsi/filesubmission) (choose *Software developer*);
other vendors have similar forms. Mention the repository URL and the attestation.

## For users today

- Install with the PowerShell script or Scoop (see the README): no prompt.
- If you downloaded the exe directly, compare its SHA-256 with `SHA256SUMS.txt`
  (`Get-FileHash .\DesktopOrganizer.exe`), then choose **More info → Run anyway** once.
