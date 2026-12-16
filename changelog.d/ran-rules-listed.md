kind: Additive
---
**`--summary` names the rules that ran and found nothing, and WSP-011 names its token.** A clean rule has no row in `--summary`, so a consumer could not tell a rule that ran from one that never did; the human summary now ends with the sorted ids of the rules that ran clean. WSP-011's Info finding (settings unverifiable) now says the token is the account `gh` has active (GH_TOKEN/GITHUB_TOKEN override) and the missing permission is repository admin (Administration: read). Reported by configurant against 0.52.0.

— lane: coderipper
