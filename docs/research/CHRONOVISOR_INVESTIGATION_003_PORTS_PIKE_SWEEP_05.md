# Chronovisor Investigation 003 — Sweep 05
## Who Owns, Operates, Dispatches, and Gets Paid?
**Research date:** 1 January 2027  
**Case:** PORTS-Pike / Flagship Project, Pike County, Ohio  
**Status:** Provisional evidence record. Some executed documents are public but redacted; the generation investment and operating agreements remain unidentified.

## Target lock

Trace the legal and contractual relationships connecting SB Energy and its project subsidiaries, the data-center landlord, the OpenAI-controlled tenant, NVIDIA, the SoftBank generation affiliate, the government-linked generation investment vehicle, JBIC/Japan Invest 3 LLC, and PJM/AEP. Distinguish:
- equity ownership and beneficial control,
- legal ownership of campus and generation assets,
- development and construction responsibility,
- operational authority,
- electricity procurement and generator dispatch,
- energy/capacity market sales,
- cost pass-through, guarantees, and residual risk.

## Executive finding

The most important new evidence is the executed August 17, 2026 Building 10 lease filed as SB Energy S-1/A Exhibit 10.48. It gives a concrete contractual answer for the **campus-side electricity procurement chain**:

1. PORTS Building 10, LLC is the landlord; SB Energy's subsidiary schedule lists it among SB Energy subsidiaries.
2. VELA I Holdings, LLC is the named tenant.
3. OpenAI Global, LLC has a controlling ownership interest in VELA and signs a direct, unconditional guaranty of VELA's lease obligations.
4. NVIDIA Corporation is the lease guarantor under a separate residual-value guaranty.
5. The landlord and its affiliates have primary responsibility and authority to procure all electricity and capacity through an Ohio-authorized competitive retail electric service provider, a defined "Power Affiliate", and power-purchase/capacity agreements with on-site and off-site generation.
6. The tenant has consent rights over power agreements and replacement counterparties, but the lease expressly prevents those consent rights from giving the tenant control over operational decisions for, or sales of energy, capacity, or ancillary services from, the gas generation facilities.
7. After ready-for-service conditions are met, the tenant bears defined third-party electricity and capacity procurement costs as a no-markup pass-through, subject to substantial exclusions. Capital/development and generation/transmission infrastructure costs are generally excluded unless specifically allocated or expressly accepted under the defined agreements.

This is a much sharper picture than the public shorthand "OpenAI leases the campus" or "NVIDIA guarantees the project." It identifies separate landlord, tenant, guarantor, electricity-procurement, and generation roles. It still does not disclose the generator owner, Power Affiliate, CRES Provider, Generation Agreements, dispatch protocol, or final revenue-sharing/offtake arrangement.

## Evidence ledger

### E05-01 — Parent control of SB Energy

**Primary source:** SB Energy, Inc., Form S-1/A Amendment No. 3, November 19, 2026.  
https://www.sec.gov/Archives/edgar/data/2133037/000162828026075026/sbenergy-sx1a3.htm

The filing's condensed financial statement notes say SB Energy, Inc. is a wholly owned subsidiary of SBE Global, LP. The beneficial ownership discussion traces SB Energy HoldCo shares through SB Energy Global Holdings One Limited, SB Energy Global Holdings Limited, and SoftBank Group Capital Limited, which is controlled by SoftBank Group Corp., directly and through SoftBank Group Overseas GK. The prospectus says SoftBank Group's voting power will make SB Energy a controlled company after the offering.

The same filing describes NVIDIA's $3 billion total investment into SB Energy in two components: a $1.5 billion prepaid forward funded August 17, 2026 and a $1.5 billion concurrent private placement of non-voting Class N shares at the IPO. The prepaid forward proceeds were contributed by Energy Global to SB Energy. The Class N shares are convertible into common stock upon transfer to a non-affiliate under specified terms. This is capital exposure and a potential equity interest, not evidence that NVIDIA has ordinary voting control of SB Energy.

OpenAI is also an investor in SB Energy and holds warrants described in the prospectus. The disclosed material does not establish OpenAI as controlling owner of SB Energy. Its control of VELA I Holdings is a separate matter addressed below.

**Interpretation:** SoftBank is the controlling parent-level actor for SB Energy; NVIDIA and OpenAI are strategic capital counterparties with separately documented contractual rights. Do not infer operational control of generation from equity investment, tenant status, or credit support.

### E05-02 — Building landlord, named tenant, and guarantors

**Primary source:** SB Energy, Form S-1/A Amendment No. 3, Exhibit 10.48, executed August 17, 2026.  
https://www.sec.gov/Archives/edgar/data/2133037/000162828026075026/exhibit1048-sx1a3.htm

The Building 10 lease identifies:
- Landlord: PORTS Building 10, LLC.
- Tenant: VELA I Holdings, LLC.
- Lease guarantor: NVIDIA Corporation.
- OpenAI Global, LLC signs a joinder as guarantor of all VELA liabilities and obligations under the lease. The joinder expressly says OpenAI Global has a controlling ownership interest in VELA and receives substantial benefit from the lease.

The signature page is executed by the parties. The lease provides for a 20-year initial term after commencement, with four five-year tenant renewal options. The landlord/tenant relationship is therefore not merely a press-release intention.

The lease permits VELA to sublet all or portions of the premises subject to the lease terms; subletting does not release VELA from its obligations. It also permits colocation arrangements under specified conditions. This means the named tenant is not necessarily the only end user of the facilities.

**Interpretation:** The legal structure is landlord subsidiary → VELA tenant → OpenAI controlling owner and guarantor; NVIDIA separately provides a residual-value guaranty. The tenant name and guarantor should not be collapsed into a single legal entity.

### E05-03 — Contractual allocation of electricity procurement authority

**Primary source:** Building 10 Lease, Exhibit 10.48, Section 4(c), pp. 14–17.  
https://www.sec.gov/Archives/edgar/data/2133037/000162828026075026/exhibit1048-sx1a3.htm

The landlord must enter a retail electric service agreement with a Competitive Retail Electric Service provider authorized in Ohio to procure service at not less than the defined Gross Utility Power. The landlord or its affiliate (the defined "Power Affiliate"), in conjunction with the CRES Provider, must arrange all electricity needed for the premises, including through arm's-length power-purchase and capacity-procurement agreements with new on-site and off-site generation facilities (the defined "Generation Agreements").

The tenant has consent rights, exercisable in its discretion subject to a reasonableness standard, over the entry into power/utility agreements, replacement of counterparties, and modifications that change availability, quality, quantity, or cost. But the lease expressly states those rights may not be exercised to give the tenant control over:
- operational decisions for gas generation facilities, or
- sales of energy, capacity, or ancillary services from those facilities,
and may not give the tenant control over use of transmission, distribution, or interconnection infrastructure.

The landlord may amend, modify, terminate, or replace power agreements without tenant consent when necessary to comply with law or a government/RTO directive.

**Interpretation:** The disclosed lease gives SB Energy's landlord side primary procurement authority and preserves generation operational/market-sale authority outside the tenant. OpenAI has meaningful commercial consent and information rights, but not contractual generator dispatch or wholesale-sale control under this lease. This does not identify the legal entity that actually operates each plant or makes each PJM market offer.

### E05-04 — Who pays for electricity, and what is excluded?

**Primary source:** Building 10 Lease, Exhibit 10.48, Section 4(c)(2)–(3), pp. 15–17.  
https://www.sec.gov/Archives/edgar/data/2133037/000162828026075026/exhibit1048-sx1a3.htm

After the applicable ready-for-service conditions are met, the tenant bears defined third-party Utility Costs actually incurred by the landlord or affiliates for procurement, delivery, and supply of electricity and capacity, including energy, capacity, ancillary services, transmission, distribution, renewable energy credits, environmental attributes, demand and standby charges, interconnection costs, and imbalance charges. These costs are passed through without markup, supported by documentation, with credits/refunds/savings passed back to the tenant.

The lease excludes from Utility Costs, among other items:
- costs arising from the landlord's failure to meet readiness or lease obligations;
- costs arising from specified landlord/affiliate misconduct or breach;
- capital, development, infrastructure improvement, and interconnection construction costs for generation/transmission/distribution/power infrastructure, except for specifically allocated transmission costs or generation costs expressly accepted by tenant in the relevant agreements;
- costs disallowed by regulators or excluded from rate base;
- certain penalties and costs arising from landlord-side failure to mitigate interruptions or delays.

The landlord and affiliates may not add a markup, profit, fee, spread, or other economic benefit to the procurement or pass-through of Utility Costs.

**Interpretation:** The tenant bears much of the ongoing, actual electricity and capacity procurement cost after readiness, but the lease does not make it automatically responsible for all generation and grid capital expenditure. The capital stack and cost responsibility for new gas plants remain in the separate government-linked generation arrangements and transmission cost-allocation process. The exact generation cost pass-through depends on what the tenant expressly agrees to in the undisclosed Generation Agreements/CRES/power purchase contracts.

### E05-05 — Tenant's information and participation rights; no general project control

**Primary source:** Building 10 Lease, Exhibit 10.48, Section 35(ee), pp. 79–80.  
https://www.sec.gov/Archives/edgar/data/2133037/000162828026075026/exhibit1048-sx1a3.htm

The landlord must provide information and notice about material matters, including power supply, generation, transmission, interconnection, utilities, and relevant regulatory filings. The tenant may review, comment, consult, and participate as an observer in material meetings, including coordination with SB Energy, AEP, PJM/RTO, DOE, and material gas suppliers. The tenant has approval rights over data-center design and incentive agreements.

The clause expressly says the landlord remains solely responsible for negotiating, submitting, executing, performing, and administering its material matters and associated liabilities. Tenant review, consultation, participation, consent, or approval does not create a partnership, joint venture, fiduciary, agency, or co-development relationship.

**Interpretation:** OpenAI receives visibility, consultation, limited consent, and specified approval rights, but the lease expressly separates those rights from responsibility for project execution and operation.

### E05-06 — Outage allocation and limits on remedies

**Primary source:** Building 10 Lease, Exhibit 10.48, Section 18, pp. 43–46.  
https://www.sec.gov/Archives/edgar/data/2133037/000162828026075026/exhibit1048-sx1a3.htm

The lease distinguishes ordinary electricity service interruptions from an "Insufficient Capacity Condition." Some outage events caused by the utility, PJM/RTO, government, or off-site/on-site gas-generation facilities outside the landlord's reasonable control are excluded from the narrower Electricity Service Interruption Event definition. The lease separately provides rent abatement for an Insufficient Capacity Condition affecting the contracted electrical capacity; the definition expressly includes outages, derates, curtailments, fuel-supply failures, and unavailability of generation, transmission, or delivery sources. It states that landlord remains responsible for delivery of contracted IT capacity notwithstanding third-party or utility failures other than tenant-caused failures.

The specific thresholds and some remedy details are redacted. Tenant remedies include rent abatement, specified credits, cure/self-help rights, and in limited circumstances termination.

**Interpretation:** The lease places meaningful delivery obligations on the landlord while defining exclusions and capped/redacted remedies. It does not establish that the campus receives priority over PJM reliability obligations or that the tenant can direct generator dispatch. The precise operational priority rules still require the Generation Agreements, CRES agreement, interconnection/market documents, and PJM rules.

### E05-07 — NVIDIA's distinct credit and governance position

**Primary sources:**
- NVIDIA Form 8-K (August 17, 2026): https://www.sec.gov/Archives/edgar/data/1045810/000104581026000069/sbeoainvidia-portsrelease.htm
- SB Energy S-1/A (November 19, 2026): https://www.sec.gov/Archives/edgar/data/2133037/000162828026075026/sbenergy-sx1a3.htm
- Building 10 Lease, Section 35(jj)–(kk), pp. 82–83.

NVIDIA's residual-value guaranty supports the initial approximately 4.25 GW-IT, with a $105 billion aggregate cap and a declining guaranteed value over the 20-year lease. NVIDIA may, at its sole discretion, extend guarantees to the remaining approximately 3.78 GW-IT. The guarantee is triggered only by specified tenant insolvency or uncured monetary default events, and terminates under specified credit-rating/replacement support/lease events. It is not a blanket guarantee of all project costs or all OpenAI obligations.

The Building 10 lease gives NVIDIA specific rights while its guaranty remains in force: VELA cannot waive or settle certain lease rights or modify/terminate the lease in a manner adverse to NVIDIA's guaranty rights without NVIDIA's prior written consent; NVIDIA can require VELA to exercise certain rights to preserve guaranty triggers. NVIDIA is a party to the lease only for the specified guaranty-protection provisions and otherwise has no general lease rights or obligations.

The SB Energy filing also says OpenAI separately compensates NVIDIA for the guaranties. NVIDIA separately invested $3 billion in SB Energy via a prepaid forward and non-voting share purchase. These are distinct transactions and should not be combined into one guarantee.

**Interpretation:** NVIDIA is not simply a passive GPU vendor. It is compute provider, limited credit-support provider, investor, and a party with narrow rights to preserve its guaranty position. The evidence does not establish that it controls SB Energy, the gas plants, or PJM dispatch.

### E05-08 — Generation asset owner/operator and investment vehicle remain unresolved

**Primary source:** SB Energy S-1/A, November 19, 2026, pp. 81 and 193.  
https://www.sec.gov/Archives/edgar/data/2133037/000162828026075026/sbenergy-sx1a3.htm

SB Energy says the 9.2 GW gas-generation facilities are expected to be operated by a SoftBank affiliate that is not an SB Energy subsidiary, on behalf of an investment vehicle jointly owned by the U.S. Department of Commerce and an entity established by JBIC. SB Energy does not expect to own or operate the generation plants. It may provide development, construction-management, or operational services, but its scope was not finalized in the prospectus.

SB Energy states that:
- the investment vehicle is expected to fund the generation facilities;
- the binding agreement it understands has been executed is between the SoftBank affiliate developing the generation and a governmental entity;
- SB Energy and its subsidiaries had no binding or non-binding agreement with a governmental entity regarding generation funding, construction, ownership, or operation as of the prospectus date;
- power allocation between PORTS, the grid, and any other users remained subject to negotiation and definitive documentation.

**Important ownership discrepancy:** An earlier SB Energy S-1/A Amendment No. 2 Exhibit 21.1 lists Portsmouth Gas DevCo, LLC and Portsmouth Gas Holdco, LLC among SB Energy subsidiaries. The later November 19 narrative says the generation operator is a SoftBank affiliate that is not an SB Energy subsidiary. The November S-1/A's Exhibit 21.1 reference appears to incorporate the earlier subsidiary schedule rather than supply a fresh schedule. This leaves a dated corporate-perimeter discrepancy; it is not resolved by assuming either document supersedes the other. The current financial-statement note lists several wholly owned subsidiaries but does not purport to provide a complete updated Portsmouth-specific ownership chart.

**Interpretation:** We can identify the intended operator category and government-linked investment structure, but not the exact generation asset owner, precise operating company, full SPV chain, or the binding agreement. This is the most important document gap in the investigation.

### E05-09 — JBIC / Japan Invest 3: public financing is real, project mapping is not complete

**Primary sources:**
- JBIC Data Book 2026: https://www.jbic.go.jp/en/information/image/JBIC-DB26EN_ALL_web_A4.pdf
- JBIC loan amendment, October 9, 2026: https://www.jbic.go.jp/en/information/press/press-2026/press_00080.html

JBIC states it holds all voting rights in Japan Invest 3 LLC (JI3), considers JI3 a subsidiary, and established it as a special-purpose vehicle with JBIC as sole equity holder to make U.S. investments under the U.S.–Japan MOU. JBIC says JI3's funding is raised from JBIC and private financial institutions. JBIC's Data Book describes the investment entities' government framework and cash-flow waterfall: 50% to the U.S. and 50% to Japan until principal and interest (including guarantee fees funded by the Japanese investment entities) have been recovered; thereafter 90% to the U.S. and 10% to Japan.

JBIC's October 9 release says it increased a JI3 loan maximum to approximately $1.976 billion, with total private co-financing approximately $5.917 billion, insured by NEXI. It describes the purpose as funding JI3 investment in a natural gas generation project under the Strategic Investment Initiative.

**Critical caveat:** The public JBIC release does not name PORTS-Pike, the generation company, the plant owner, or the Commerce/JBIC jointly owned investment vehicle described in SB Energy's S-1/A. The $5.917 billion facility must not be treated as a proven PORTS-Pike disbursement or as proof that JI3 is the named JBIC member of the project-specific jointly owned investment vehicle. The exact link remains a tracing task.

## Provisional control-and-cash-flow map

| Layer | Entity / party | What is established | What is not established |
|---|---|---|---|
| Parent control | SoftBank Group | Controls SB Energy through disclosed parent chain | Day-to-day decisions for government-linked generation SPV |
| Campus developer/landlord | SB Energy / PORTS Building LLCs | SB Energy intends to build, own, and operate data-center campus; Building 10 landlord is PORTS Building 10 LLC | Final ownership/security structure of every building, lender rights |
| Campus tenant | VELA I Holdings LLC | Named tenant under Building 10 lease | Full corporate ownership chain beyond OpenAI's stated controlling interest |
| Tenant parent/guarantor | OpenAI Global LLC | Controls VELA and guarantees its lease obligations | Direct ownership of gas-generation assets |
| Credit support / strategic capital | NVIDIA | Limited residual-value guaranty, narrow guaranty-protection rights, $3B SB Energy investment, exclusive compute provider | General control of SB Energy or generation dispatch |
| Campus electricity procurement | Landlord / Power Affiliate / CRES Provider | Landlord side has primary authority and responsibility; tenant has defined consent rights | Actual identity of Power Affiliate/CRES Provider and signed agreements |
| Gas generation developer | Portsmouth Gas DevCo | Named developer in PJM and OPSB records | Final asset owner and operator; subsidiary discrepancy unresolved |
| Generation operator | SoftBank affiliate outside SB Energy per later S-1/A narrative | Expected to operate facilities for government-linked vehicle | Legal name and definitive operating agreement |
| Generation investor/owner vehicle | Commerce + JBIC-established entity, per SB Energy | Expected jointly owned investment vehicle | Entity name, capitalization, governance, asset title, relationship to JI3 |
| Japanese financing | JBIC / JI3 / private lenders / NEXI | JI3 is JBIC-controlled; loan and co-financing ceiling disclosed; NEXI insures private lenders | Project-specific allocation/disbursement and recourse |
| Grid / market | AEP Ohio / PJM | AEP transmission and retail utility roles; PJM regional planning and market rules | Final CIR/GIA, market seller, dispatch agent, actual energy/capacity settlements |

## Hypothesis update

### H-A — Infrastructure follows anticipated demand
**Substantially supported, but still conditional.** The campus has executed long-term leases through a controlled tenant entity, OpenAI parent guaranty, and NVIDIA credit support. The lease creates a real commercial demand commitment, but rent and obligations are phased and readiness-for-service conditioned. No lease income had been recognized for the PORTS facilities as of September 30, 2026, because they had not been delivered or made available.

### H-B — Infrastructure helps manufacture demand
**Plausible, not proven.** The lease structure shows how the campus developer can procure and coordinate a large power system, pass through defined operating costs, and build an integrated industrial site. The public-private generation structure may shape the regional grid and energy market. But the record does not establish fabricated demand, concealed control, engineered risk transfer, or inevitable public losses.

## Key deductions

1. **Ownership, procurement, dispatch, and use are distinct rights.** SB Energy landlord entities own/lease the campus infrastructure; a separate power procurement chain is responsible for obtaining energy and capacity; the tenant's consent rights do not include generator operational or market-sale control.
2. **OpenAI's direct role is more nuanced than the press-release shorthand.** VELA is the named lease tenant; OpenAI Global controls VELA and guarantees the lease. OpenAI is not thereby shown to own the gas plants.
3. **NVIDIA has leverage, but not general control.** It is exclusive compute provider, investor, residual-value guarantor, and has narrow consent/step-in rights to preserve its guarantee. These do not establish dispatch control or parent-level control of SB Energy.
4. **Operating electricity cost and infrastructure capital cost are allocated differently.** The lease passes through defined utility procurement costs without markup, while generally excluding capital/development costs unless separately allocated or expressly accepted.
5. **The generator's true owner/operator and its cash waterfall remain unknown.** The public MOU, JBIC releases, and SB Energy prospectus describe the framework but do not expose the executed project vehicle agreement, asset-holding structure, or final revenue allocation.
6. **The $5.917B JI3 co-financing facility is not yet project-mapped.** It is evidence of a natural-gas generation investment under the initiative, not proof of a specific PORTS-Pike loan disbursement.
7. **The binding SoftBank-government agreement is acknowledged but not produced.** SB Energy says it understands the agreement exists, but does not identify the government counterparty or reproduce the contract in the cited prospectus section.

## Highest-priority unresolved documents

1. The executed binding agreement between the SoftBank generation affiliate and the government entity mentioned by SB Energy.
2. The legal name, ownership, board/governance rights, capitalization, and asset-title chain of the Commerce/JBIC-linked generation investment vehicle.
3. The identity and ownership of the actual gas-plant owner, operator, and Portsmouth Gas DevCo/Portsmouth Gas Holdco after the subsidiary-list discrepancy.
4. The Generation Agreements, CRES Agreement, Power Purchase Agreements, capacity procurement agreements, and Services Agreement (including any confidential or redacted schedules).
5. The identity of the PJM market participant, capacity-market seller, scheduling coordinator, and party with dispatch authority for each generator.
6. Final JI3 loan documents, private co-lender identities, NEXI insurance conditions, project allocation, disbursements, guarantees, and recourse.
7. The full OpenAI/Vela lease set and NVIDIA residual-value guaranties, including all redacted schedules, amendments, and the separate agreement compensating NVIDIA for its guarantees.
8. The final State Agreement Approach Agreement, definitive cost allocation, PUCO orders, and FERC decisions.
9. Operating rules for scarcity, generator outages, fuel interruptions, PJM emergencies, curtailment, and campus load shedding.
10. Actual power, capacity, and ancillary-service market settlements, plus realized tenant utility pass-through costs.

## Primary source list

- SB Energy S-1/A Amendment No. 3 (19 November 2026): https://www.sec.gov/Archives/edgar/data/2133037/000162828026075026/sbenergy-sx1a3.htm
- SB Energy Exhibit 10.48, Building 10 Lease (17 August 2026): https://www.sec.gov/Archives/edgar/data/2133037/000162828026075026/exhibit1048-sx1a3.htm
- SB Energy earlier Exhibit 21.1 subsidiary list (S-1/A Amendment No. 2): https://www.sec.gov/Archives/edgar/data/2133037/000162828026062846/exhibit211-sx1a2.htm
- NVIDIA Form 8-K (17 August 2026): https://www.sec.gov/Archives/edgar/data/1045810/000104581026000069/sbeoainvidia-portsrelease.htm
- JBIC Data Book 2026: https://www.jbic.go.jp/en/information/image/JBIC-DB26EN_ALL_web_A4.pdf
- JBIC JI3 financing amendment (9 October 2026): https://www.jbic.go.jp/en/information/press/press-2026/press_00080.html
- PJM FERC Docket ER27-126-000 Study Agreement (13 October 2026): https://www.pjm.com/pjmfiles/directory/etariff/FercDockets/9925/20261013-er27-126-000.pdf
- OPSB PORTS-Pike project page: https://opsb.ohio.gov/about-us/resources/ports-pike
- OpenAI PORTS-Pike announcement (17 August 2026): https://openai.com/index/openai-joins-ports-pike-project/

## Research integrity

- The lease is a filed, executed contract but contains extensive redactions. Do not infer the missing commercial terms.
- The landlord's procurement authority is not the same as generator dispatch authority. The lease expressly excludes tenant control of gas-plant operations and energy/capacity/ancillary-service sales.
- The named tenant, controlling owner/guarantor, landlord, and NVIDIA guarantor are distinct legal actors.
- The $5.917B JI3 facility is not proven to be allocated to PORTS-Pike in the public JBIC release.
- The dated subsidiary-list discrepancy is unresolved.
- This record is provisional as of January 1, 2027. It does not establish wrongdoing, secret coordination, or inevitable ratepayer harm.
