# To do by hand

Things only the owner of this repository can do.

- [ ] Protect `master` and `rebuild-claude`. Open [Settings, Branches](https://github.com/mterry/SevenHelms/settings/branches) and add a rule for each of the two names:
  - Require a pull request before merging.
  - Require status checks to pass: `engine` and `model`, and for `rebuild-claude` also `review`.
  - Do not allow bypassing the settings above, or the rule won't bind you or anything that works in your name.
