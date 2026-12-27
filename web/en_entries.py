"""The English pages for each situation that brings someone to the site: the twins of the entry() pages in pages.py.

Translated from pages.py.  Link to another English page with e("<page>"), to a chapter of the English
guide with ge("<norwegian slug>", text).
"""
from build import META, NAME, a, closing, e, facts, ge, job, kv, page_head, section, table


def ask_panel():
    """The guide's own question, in the app's English, with the example company."""
    return """<figure class="panel ask" aria-label="The guide asks what a payment to the owner was">
    <p class="step">Books for 2025 · step 5 of 12</p>
    <p class="q">On 15.06.2025, 10 000 kr went out of the account, with the text “Utbytte til aksjonaer”. What was it?</p>
    <p class="why">Money is going to the owner, and there is no dividend payable from last year to cover it. Only you know what the payment is.</p>
    <ul>
      <li><b>Repayment of the loan the company owes you</b>Reduces “shareholder loan”. Neither the result nor equity changes, and it is not a dividend.</li>
      <li><b>Dividend decided this year, with a decision dated 15.06.2025 or earlier</b>Reduces equity this year and is reported in the shareholder register return. The minutes of the meeting that decided it are the supporting document.</li>
      <li class="stop"><b>A loan from the company to you</b>A claim on a shareholder is outside what {N} books, and it has tax rules of its own.<span>If you choose this, the guide stops: an accountant must do the books for the year.</span></li>
      <li class="stop"><b>Another repayment of paid-in capital</b>A reduction of the share capital, for example. It needs decisions of its own and is outside what {N} books.<span>If you choose this, the guide stops.</span></li>
    </ul>
    <p class="fine" style="padding-top:1rem">This is how the app puts the question, here with the example company that comes with it.</p>
  </figure>"""


def deadlines_panel():
    return kv("Four deadlines in the year", [
        ("The shareholder register return<small>RF-1086, to Skatteetaten</small>", "31 January", False),
        ("The tax return<small>with the business specification, to Skatteetaten</small>", "31 May", False),
        ("The ordinary general meeting<small>approves the accounts, decides any dividend</small>", "30 June", False),
        ("The annual accounts<small>to the Register of Company Accounts in Brønnøysund</small>", "31 July", False),
    ], "When a Skatteetaten deadline falls on a Saturday, a Sunday or a public holiday, it moves to the next working day (skatteforvaltningsloven § 5-5), and {N} shows you the new date. The deadline at Regnskapsregisteret does not move, and the fee starts to run on 1 August. Press “Add to calendar” in {N} and the deadlines for the next ten years go into your calendar, with a reminder before each one.")


def review_panel():
    return f"""<figure class="panel after"><p class="panel-title">gjennomgang-2025.md</p><ul>
    <li><div><b>What rests on your answers</b><p>Every answer you gave the guide, line by line.</p></div></li>
    <li><div><b>What the rules decided</b><p>Every line {NAME} booked without asking you, with the rule it followed.</p></div></li>
    <li><div><b>The tax calculation, step by step</b><p>The route from the result in the accounts to taxable income and tax.</p></div></li>
    <li><div><b>The supporting documents and the checks</b><p>Which documents are attached, which are missing, and what has been checked.</p></div></li>
  </ul><p class="fine">Everything is in one file, and your national identity number is not in it.</p></figure>"""


def entry(page, title, desc, headline, h1, lede, pic, alt, quote, blocks, does, ask=None, read=()):
    META[("en", page)] = (title, desc, headline)

    def make():
        out = page_head(h1, lede, pic, alt) + job(quote)
        for i, (h, items) in enumerate(blocks):
            out += section(h, facts(items) if isinstance(items, list) else f"<div>{items}</div>")
        out += f'<section class="more"><h2>How {NAME} helps with this</h2><div><div class="note-box does"><ul>{"".join(f"<li>{d}</li>" for d in does)}</ul></div>'
        if ask:
            out += f'<div class="note-box warn"><h3>Settle with an accountant</h3><ul>{"".join(f"<li>{x}</li>" for x in ask)}</ul></div>'
        out += "</div></section>"
        if read:
            out += section("Read on in the bookkeeping guide", '<ul class="rows">' + "".join(f'<li><h3>{ge(s, t)}</h3><p>{d}</p><p class="row-note"></p></li>' for s, t, d in read) + "</ul>", wide=True)
        return out + closing("en")
    return make


first = entry(
    "first", "A holding company’s first year: what has to be filed, and when?",
    "What a new holding company must file in its first year, which figures you need from its incorporation, and why it pays to start in February.",
    "Your holding company’s first year",
    "Your holding company’s first year", "A holding company is a limited company like any other. It therefore has a duty to keep accounts and to keep books, even when hardly anything happens in it.",
    "how", "The squirrel pointing at a list of seven items on the wall",
    "“I set up a holding company because someone told me I should. What have I actually signed up for?”",
    [("What you have signed up for", [
        ("You must keep the books", "Every krone that goes into or out of the account has to be booked and backed by a document, and that applies to the bank fees just as much as to the dividend."),
        ("You have four deadlines a year", "The shareholder register return (aksjonærregisteroppgaven), the tax return (skattemeldingen), the general meeting (generalforsamlingen) and the annual accounts (årsregnskapet) each have a deadline of their own. The three filings rest on the same accounts, so once the books are done, most of the work is done."),
        ("You must keep it all for five years", "The accounts, the specifications and the supporting documents must be kept for five years after the end of the financial year (bokføringsloven § 13, the Bookkeeping Act), so that you can produce them if anyone asks."),
     ]),
     ("What you need in the first year", [
        ("The figures from the incorporation", "You need the share capital, what was put in when the company was set up (money or shares), and the cost price of each shareholding the company owns."),
        ("The opening balance", "The opening balance is the set of figures the company starts the year with. If the company existed for a while before you began to keep its books yourself, you need the balance sheet on 31 December of the year before and the loss carried forward (fremførbart underskudd), which is the losses of earlier years that can be set against later profits. If you are taking over from an accountant, these are exactly the figures to ask for."),
        ("The bank file", "You download every transaction from 1 January (or from the incorporation) to 31 December from your online bank, as a CSV file."),
     ]),
     ("Start in February", [
        ("February is better than July", "Nobody is good at something they do once a year, least of all a fortnight before the deadline. The bank’s year-end statement arrives in January, and from then on you have what you need to do the year at leisure."),
        ("The share value comes later", "The tax return needs the tax value of the shares (formuesverdien), which is given in RF-1088, the shareholder statement (aksjeoppgaven) that Skatteetaten sends to shareholders. You can do the books long before it arrives."),
        ("Have someone look over the first year", f"The first year is the one where an accountant has most to add, because a checked year becomes the template for all those that follow. {a(e('review'), 'How to do it with a single file')}."),
     ])],
    ["<code>ekorn start</code> creates <code>selskap.yaml</code>, the file that holds the company’s fixed details. It explains every field, including how to enter shares that were put into the company when it was set up.",
     "In the first year the guide asks about any loss carried forward and last year’s figures, and it checks that the shares add up to the share capital.",
     "Every time you open the app, you see the four deadlines and how many days are left until each of them."],
    ["The opening balance, if the company has a history whose books you did not keep yourself.",
     "A first financial year that is shorter or longer than a calendar year. Do not do such a year with {N} until an accountant has looked at it.",
     "Whether the company has opted out of audit. That is decided at incorporation or by the general meeting (aksjeloven § 7-6, the Limited Liability Companies Act)."],
    [("aret-steg-for-steg", "The whole year, in the right order", "The order the work has to be done in."), ("tre-innsendinger-og-frister", "What to file, and when", "What goes to whom, and when."),
     ("sporsmal-til-regnskapsforer", "What to ask your accountant", "Especially useful in the first year.")])

needacc = entry(
    "needacc", "Does a holding company need an accountant? And an auditor?",
    "The law does not require a limited company to use an accountant, but the board is responsible. When you should use one anyway, and what a one-hour review covers.",
    "Do I need an accountant?",
    "Do I need an accountant?", "No, the law does not require one. Responsibility still lies with the board, whoever keeps the books, and in some years you should use one.",
    "accountant", "The squirrel and an owl in spectacles at the desk, the owl holding a checklist",
    "“There are twenty lines on the bank statement a year. Do I really have to pay someone for this?”",
    [("What the law says", [
        ("No duty to use an outside accountant", "The company’s duty is to keep accounts. Who keeps them is for you to choose."),
        ("The board is responsible", "The board must keep itself informed of the company’s financial position and see to it that the accounts and the management of its assets are subject to proper control (aksjeloven § 6-12, the Limited Liability Companies Act). That holds even when you are the whole board."),
        ("Everyone on the board signs", "The annual accounts must be signed by every member of the board (regnskapsloven § 3-5, the Accounting Act)."),
     ]),
     ("And what about an auditor?", [
        ("Audit can be opted out of", "The general meeting can decide that the annual accounts are not to be audited when the company is below thresholds for operating revenue, balance-sheet total and employees (aksjeloven § 7-6). The founders can do the same in the memorandum of incorporation."),
        ("The thresholds are set in regulations", "The amounts are laid down in regulations and can change, so read the current figures at the Brønnøysund Register Centre (Brønnøysundregistrene) before you decide. A parent company must meet the conditions for the group taken as a whole."),
        ("The decision must be registered", "It has no effect until it has been registered in the Register of Business Enterprises (Foretaksregisteret)."),
     ]),
     ("Use an accountant all the same when", [
        ("It is the first year", "You then have a checked template for the years after, and that is the most important advice on this whole site."),
        ("The year falls outside what the app books", "That covers loans to the owner, an overdraft facility, a reduction of the share capital, mergers and demergers, unlisted shareholdings in foreign companies, and assets other than shares, units in Norwegian equity funds, loans to other companies and bank deposits."),
        ("You have sold a shareholding", f"{NAME} books the sale, but the calculation of the gain and the exceptions in the participation exemption (fritaksmetoden) are worth a look from someone who knows them."),
        ("You would rather not carry it alone", "An accountant bears professional responsibility, and a tool does not."),
     ])],
    ["The app does the year from the bank file, so you can buy a review from an accountant instead of paying for all the bookkeeping.",
     f"It writes a single file with everything an accountant needs to look over the year. {a(e('review'), 'About the review file')}.",
     "It stops when the year is beyond what it can book, and tells you that an accountant must take over."],
    ["Whether your company meets the conditions for opting out of audit.",
     "What a review ought to cost. Ask two accountants for a price and compare."],
    [("sporsmal-til-regnskapsforer", "What to ask your accountant", "A list you can take with you."), ("bokforingsmodellen", "What is booked, line by line", "So that you know what the app has done.")])

deadline = entry(
    "deadline", "Deadline approaching: annual accounts, tax return, shareholder register return",
    "Had a letter about a fee or a fine? File first, because the amount grows until you do. What the letters mean, and when to use another route than {N}.",
    "The deadline is close",
    "The deadline is close", "File first, and let everything else wait until afterwards. A letter about a fee or a fine means something is missing, and the amount keeps growing until you have filed it.",
    "deadline", "The squirrel pointing at a calendar with one day circled, an hourglass on the desk",
    "“I just need to get this filed before the deadline.”",
    [("The four deadlines", f"<div>{deadlines_panel()}</div>"),
     ("Have you had a letter?", [
        ("From Regnskapsregisteret: a late-filing fee", "This letter is about the annual accounts, and the first thing to do is to <strong>send the annual accounts</strong>. If they have not been sent before 1 August of the year after the financial year, the fee (forsinkelsesgebyr) runs until the duty to file has been met, though for no more than 26 weeks (regnskapsloven § 8-3, the Accounting Act). On the day the annual accounts are filed, the fee stops growing."),
        ("From Skatteetaten: a coercive fine", "This letter is about the tax return or the shareholder register return, and here too you begin by <strong>filing what is missing</strong>. The coercive fine (tvangsmulkt) runs for every day and exists to get the information filed (skatteforvaltningsloven § 14-1, the Tax Administration Act), so it stops growing once you have filed. In total it cannot exceed 50 times the court fee (rettsgebyret)."),
        ("Pay the fee on time", "If the late-filing fee is not paid within three weeks of the demand, the board members are jointly and severally liable for it (§ 8-3, second paragraph). If you are the whole board, that means the claim can be made against you personally."),
        ("Then you can apply to be let off", "Regnskapsregisteret can waive the fee wholly or in part when the delay was caused by circumstances outside the company’s control, or when special reasons of fairness justify it (§ 8-3, third paragraph). Skatteetaten can reduce or cancel a fine that has run up, for special reasons that existed when it was imposed (§ 14-1, third paragraph). The order is still the same: you file first and apply afterwards."),
        ("What do I do today?", "Type <code>ekorn letter gebyr</code> or <code>ekorn letter tvangsmulkt</code>, and {N} explains what the letter means, which years in the folder have not been filed, and what the next step is for each of them."),
        ("The amounts, and how to apply", f"The rates and how to apply are set out by {a('https://www.brreg.no/', 'the Brønnøysund Register Centre at brreg.no')} (the late-filing fee) and by {a('https://www.skatteetaten.no/', 'the Tax Administration at skatteetaten.no')} (the coercive fine). The amounts change from year to year, so that is where to read them."),
     ]),
     ("The order of work when time is short", [
        ("1. The books first", "All three filings rest on the accounts, so until the books are done, you have nothing to file."),
        ("2. Then the filing with the nearest deadline", "The shareholder register return needs the shareholders and the dividend that has been paid. The tax return needs the tax value of the shares as well."),
        ("3. Then the general meeting", "The annual accounts cannot be sent until the general meeting has adopted them, which must happen within six months of the end of the year (aksjeloven § 5-5, regnskapsloven § 3-1)."),
     ])],
    ["Every time you open {N}, it shows which deadline comes first and what is missing before you can file for it.",
     "An ordinary year asks few answers of you, as long as the bank file and last year’s figures are to hand.",
     f"{NAME} sends the three filings from the app. The first time, though, the company has to be set up with Maskinporten, and the approvals there can take longer than you have. If the set-up is not ready, use whichever route gets the filing in today. {a(e('send'), 'Submitting')}."],
    ["An application to have a fee or a fine waived.", "What to do when filings are missing for several years."],
    [("tre-innsendinger-og-frister", "What to file, and when", "What has to be filed, with whom, and when."), ("aret-steg-for-steg", "The whole year, in the right order", "So that it is not a rush next year.")])

received = entry(
    "received", "Dividend from a subsidiary to a holding company: the participation exemption and 3 %",
    "A dividend to a holding company is mostly tax-free. When three per cent is taxed all the same, and why owning more than 90 per cent makes the difference.",
    "The company has received a dividend",
    "The company has received a dividend", "A dividend paid to a limited company is largely tax-free, and that is the very reason holding companies exist. Three per cent of the dividend is nonetheless often taxable.",
    "dividend", "The squirrel at a desk with three stacks of coins and a list",
    "“A dividend has come into the company’s account. Will there be tax on it?”",
    [("The main rule", [
        ("The participation exemption", "A limited company is exempt from tax on lawfully distributed dividends and on gains from selling shares, and gets no deduction for losses (skatteloven § 2-38, first and second paragraphs, the Tax Act). This is the participation exemption (fritaksmetoden)."),
        ("Three per cent all the same", "Three per cent of the exempt dividend is nevertheless treated as taxable income (§ 2-38, sixth paragraph, letter a)."),
        ("The exception in a group above 90 %", "The three per cent rule does not apply when the companies belong to the same group and the parent company owns more than nine tenths of the shares and holds a corresponding share of the votes (§ 2-38, sixth paragraph, letter c, read with § 10-4)."),
     ]),
     ("A worked example", f"""<p>The holding company owns 40 % of a company and receives 100 000 kr in dividend. It has 1 500 kr in bank fees and 300 kr in interest income.</p>
{table(["", "Amount"], [("3 % of the dividend", "3 000 kr"), ("Interest income", "300 kr"), ("Operating costs", "− 1 500 kr"), ("Taxable income", "1 800 kr"), ("Tax, at the 22 % that {N} uses", "396 kr")])}
<p>Had the holding been above 90 %, the dividend would have been wholly tax-free, and the year would have shown a loss of 1 200 kr, which can be carried forward and set against later years.</p>"""),
     ("What the participation exemption does not cover", [
        ("Low-tax countries and small holdings outside the EEA", "The section has exceptions for companies in low-tax countries and for holdings of less than ten per cent outside the EEA (§ 2-38, third paragraph)."),
        ("Interest", "Interest from the bank is ordinary income for the company and fully taxable."),
        ("Your own tax", "The participation exemption applies only to the company. If you take the money on out to yourself, other rules govern your own tax."),
     ])],
    ["The app recognises a dividend from a company you have entered as a shareholding, and books it without asking.",
     "It applies the three per cent rule from the size of the holding: above 90 % means no tax on the dividend, and 90 % or less means three per cent.",
     "When taxable income turns positive, it books the tax charge as a line of its own and tax payable (betalbar skatt) in the balance sheet.",
     "It asks for the dividend statement from the paying company as a recommended supporting document."],
    ["Dividends from foreign companies.", "When your share of the votes differs from your share of the company.", "The tax rate for the year. {N} uses 22 %, and the current rate is set in the Storting’s tax resolution."],
    [("fritaksmetoden", "The participation exemption and the three per cent", "The whole chapter."), ("skatt-og-underskudd", "Tax, and losses from earlier years", "How the tax is worked out in a quiet year."),
     ("datterselskap-eller-andre-aksjer", "The shares the company owns", "The three thresholds: 20, 50 and 90 per cent.")])

loan = entry(
    "loan", "Shareholder loan to a limited company, and money taken out: what was it?",
    "Money you put into your holding company or took out of it can be a loan, a repayment, a dividend or a loan to you. What each of them means.",
    "Money between you and the company",
    "Money between you and the company", "Money you put in is usually a loan to the company. Money you take out is one of four things, and only you know which.",
    "home", "The squirrel at the desk with a laptop and a checklist",
    "“I moved money between myself and the company. What was that, exactly?”",
    [("Money in from you", [
        ("A loan to the company", "Usually the company borrows the money from you and owes it back to you. The loan affects neither the result nor the equity."),
        ("Write a loan agreement", "The agreement says how much you lent and when, whether interest is to be paid, and when the money is to be repaid. It is the supporting document, the evidence, for the debt."),
        ("Or an increase in share capital", "That takes a decision of the general meeting and registration in the Register of Business Enterprises (Foretaksregisteret), and the share capital changes. The app books the money paid in once the shareholders have paid for new shares and the increase has been registered in the year."),
     ]),
     ("Money out to you", f"<div>{ask_panel()}</div>"),
     ("Why the difference matters", [
        ("For you", "A dividend is taxable for you and goes into the shareholder register return (aksjonærregisteroppgaven). Repayment of a loan you have made is not income."),
        ("For the company", "A dividend needs a decision and cover in the last approved balance sheet, whereas repaying a loan needs only that the loan exists."),
        ("A loan to you is something else", "The company may give credit to a shareholder only within what it could distribute as dividend, and against satisfactory security (aksjeloven § 8-7, the Limited Liability Companies Act). For a shareholder who is a person, such credit is taxed as dividend (skatteloven § 10-11, fourth paragraph, the Tax Act)."),
        ("Larger agreements", "Agreements between the company and a shareholder in which what the company provides is worth more than 2.5 % of the balance-sheet total must be approved by the board with a written statement, with exceptions that include agreements under 100 000 kr (aksjeloven § 3-8)."),
     ])],
    ["The app books money in from the owner as a loan from the shareholder (lån fra aksjonær) when the bank text says loan or you confirm it, and otherwise asks whether it was a loan or equity.",
     "It asks what a payment out was when it could be more than one thing, instead of treating it as payment of last year’s dividend payable (avsatt utbytte) without asking.",
     "It blocks a repayment larger than what the company actually owes you.",
     "It books a repayment of paid-in share premium once the general meeting has decided it, and stops on a loan from the company to you and on a reduction of the share capital. An accountant must then do the books for the year.",
     "It flags answers that contradict the bank’s text, for instance when a payment marked “utbytte” (dividend) is answered as repayment of a loan."],
    ["Whether an agreement between you and the company needs the board’s approval under § 3-8.", "Interest on the loan. Interest to the owner cannot be booked in the app, and it tells you so.", "Anything that looks like a loan from the company to you."],
    [("lan-fra-eier", "When you lend the company money", "The whole chapter."), ("utbytte-og-dekning", "How much dividend the company can pay", "When the payment was a dividend.")])

payout = entry(
    "payout", "Dividend from a holding company to yourself: how much, and how?",
    "How much aksjeloven § 8-1 lets a holding company pay out, who decides it, why the minutes are never backdated, and what it means for your own tax.",
    "Paying yourself a dividend",
    "Paying yourself a dividend", "The company may distribute what is left once the share capital and other restricted equity are covered, reckoned from the last approved balance sheet.",
    "dividend", "The squirrel at a desk with three stacks of coins and a list",
    "“Can I take a dividend this year, and how much?”",
    [("How much", [
        ("Cover in the last approved balance sheet", "The company may pay a dividend only so far as it is left with net assets that cover the share capital and other restricted equity. The calculation rests on the balance sheet in the last approved annual accounts (aksjeloven § 8-1, first paragraph, the Limited Liability Companies Act)."),
        ("Sound equity and liquidity", "The company must also have sound equity and liquidity after the distribution (§ 8-1, fourth paragraph, read with § 3-4). That is a judgement for the board to make, and it cannot be calculated."),
        ("Loans to shareholders are deducted", "Credit given to shareholders before the balance-sheet date must, as a rule, be deducted from what can be distributed (§ 8-1, second paragraph)."),
     ]),
     ("Who decides, and when", [
        ("The general meeting decides", "The general meeting (generalforsamlingen) decides the dividend on the board’s proposal, and never more than the board has proposed or will accept (§ 8-2)."),
        ("Two routes", "A dividend for the financial year is decided when the annual accounts are approved, and it then appears as dividend payable (avsatt utbytte) in the balance sheet on 31 December, that is, as a debt the company owes you. A dividend can also be decided later in the year, on the basis of the last approved accounts."),
        ("Payment within six months", "The payment date cannot be set later than six months after the decision (§ 8-3)."),
        ("Never backdated", "The decision must exist before the money goes. If the dividend has already been paid, minutes written afterwards cannot pretend to have decided it."),
     ]),
     ("Your own tax", [
        ("Taxable for you", "A dividend to a shareholder who is a person is taxable income, after a shielding deduction (skjerming), and it is grossed up by a factor before it is taxed (skatteloven § 10-11, the Tax Act). This belongs in your own tax return."),
        ("Reported by the company", "A dividend paid goes into the shareholder register return (aksjonærregisteroppgaven), and from there into your pre-filled tax return."),
     ])],
    ["The app works out whether a proposed dividend is covered, and when it is not, blocks the choice and explains why.",
     "It books the dividend for the year as a debt in the balance sheet, so that paying it the following year only settles the debt.",
     "For a dividend decided during the year, it requires a decision dated no later than the day of payment, and it never writes the decision after the fact.",
     "It writes the minutes (protokollen) from the checked accounts, and carries the date of the decision into the shareholder register return the following year."],
    ["Whether equity and liquidity are sound after the distribution. The app works out the cover, but it does not judge soundness.", "A dividend based on an interim balance sheet or on an authority given to the board, which the app does not book.", "Your personal tax on the dividend."],
    [("utbytte-og-dekning", "How much dividend the company can pay", "The whole chapter."), ("protokollen", "The general meeting and its minutes", "What the minutes must contain, and who signs them.")])

review = entry(
    "review", "Having an accountant review your holding company: one file with everything they need",
    "You keep the books yourself and want an accountant to look them over. {N} puts your answers, the rules, the tax and the documents in one file, with no ID numbers.",
    "Having an accountant look it over",
    "Having an accountant look it over", "Give your accountant one file that shows what you answered, what the rules decided, how the tax was worked out, and what is documented.",
    "accountant", "An owl in spectacles holding a checklist, the squirrel sitting at the desk beside it",
    "“I want someone who knows this to look it over once. I want to pay for an hour, not for a year.”",
    [("How to do it", f"""<pre style="background:var(--paper);box-shadow:0 0 0 1px var(--line);border-radius:14px;padding:1rem 1.2rem;overflow-x:auto;font:400 .9rem/1.6 ui-monospace,Menlo,Consolas,monospace">ekorn review 2025 --til gjennomgang-2025.md</pre>
<p>You can also press <strong>Show the review</strong> on the year card in the app. Send the file, ideally with a link to {a(e("accountant"), "the page for accountants")}, which explains what they have been given.</p>"""),
     ("What the file contains", f"<div>{review_panel()}</div>"),
     ("When in the year", [
        ("After the supporting documents, before the minutes", "Then whatever is found can be put right before anything has been decided or sent."),
        ("Above all in the first year", "That is when the opening balance, the loss carried forward and the way you have answered are checked, and the years after follow the same pattern."),
        ("Whenever something is unusual", "If you have sold a shareholding, received a dividend for the first time or taken money out, someone should look at that year too."),
     ])],
    ["The app gathers everything into one file, without national identity numbers.",
     "It marks what an accountant ought to look at, such as payments to the public sector booked as a cost, and answers that contradict the bank’s text.",
     "It overwrites no file except an earlier review.",
     "If you would like a round before the accountant, an AI assistant can read the same file with a critical eye. The assistant changes nothing."],
    None,
    [("sporsmal-til-regnskapsforer", "What to ask your accountant", "The questions that get the most out of the hour.")])


PAGES = {"first": first, "needacc": needacc, "deadline": deadline, "received": received, "loan": loan, "payout": payout, "review": review}
