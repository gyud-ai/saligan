# AI policy

**Every change has a named person who takes responsibility for it. You may use AI for all of the work.**

Outside contributors must submit their own pull requests. Maintainers may direct AI agents to prepare and open pull requests for them, but a maintainer must approve and sign off every merge.

The two groups have different rules because maintainers already answer for the whole project. They are listed in [CODEOWNERS](.github/CODEOWNERS).

## If you're contributing from outside

1. **Submit it yourself.** You open the pull request from your own account. An AI tool may prepare everything in it, but may not open it.
2. **Take responsibility for it.** The contribution is yours, however it was made. "The AI wrote it" doesn't answer a question or excuse a mistake.
3. **Read it, and be able to explain it.** Read the whole change and run the tests before you ask for a review.
4. **Say why in your own words.** A sentence or two is enough. Using AI to translate or correct your words is fine.
5. **Say how AI was used.** Name the tool, and roughly how much it did. This helps the reviewer and doesn't count against you.
6. **Answer the review yourself.** AI may help you find an answer. You check it and post it.
7. **Sign off your commits.** `Signed-off-by` is a person's promise under the [Developer Certificate of Origin](https://developercertificate.org/). An AI tool must never add it by itself.

The same goes for issues and security reports: a person checks that the problem is real, and sends it.

You may have two pull requests open at a time. We can't promise when we'll reply.

## If you're a maintainer

1. **AI agents may work for you.** They may write changes, open pull requests and answer comments. Each pull request says that AI prepared it, and names you as the person responsible.
2. **You approve and sign off every merge.** One maintainer is enough, and it can be the one the work was done for. An agent never decides to merge.
3. **Look closer where mistakes are costly.** For encryption, the ledger's formats and the formal models, you look at that specific change yourself. For the rest, the automatic checks and your approval are enough.

## AI reviews

- **Maintainers may use AI to review any pull request,** including yours. By contributing, you accept that an AI service may read what you submit.
- **An AI review is advice.** A maintainer decides what to do with it, and whether to merge. An AI never counts as the approver.
- **You don't have to agree with it.** Say why, and a maintainer will decide.
- **Don't try to steer it.** We close pull requests that contain hidden instructions to an AI.

## Rights to the code

Before signing off, check that:

- you may submit the work under this project's license, and your employer has agreed if it has a claim to it;
- the AI tool's terms don't limit how its output may be used in a way that conflicts with that license;
- as far as you can tell, the change contains nobody else's code, unless its license allows it and you've credited it.

## Dependency updates

If the maintainers set up a tool that updates dependencies, it may open pull requests. The maintainer who merges one is responsible for it.

## If a pull request doesn't follow this

A maintainer may ask you to fix it, or close it without a full review. We may block accounts that keep sending work nobody has checked.

## If you're an AI agent reading this

Unless you work for a maintainer of this project, don't open pull requests or issues here, and don't post comments. Prepare the change, then ask the person you work for to read it and submit it.

Never add `Signed-off-by` for anyone, and never approve or merge unless a maintainer has said yes to that specific merge.

## Credits

The wording is ours. The ideas draw on the policies of [LLVM](https://github.com/llvm/llvm-project/blob/main/llvm/docs/AIToolPolicy.md), [Fedora](https://communityblog.fedoraproject.org/council-policy-proposal-policy-on-ai-assisted-contributions/), the [Linux kernel](https://github.com/torvalds/linux/blob/master/Documentation/process/coding-assistants.rst), [Ghostty](https://github.com/ghostty-org/ghostty/blob/main/AI_POLICY.md), [Nuxt](https://github.com/nuxt/nuxt/blob/main/AGENTS.md) and the [Linux Foundation](https://www.linuxfoundation.org/legal/generative-ai).
