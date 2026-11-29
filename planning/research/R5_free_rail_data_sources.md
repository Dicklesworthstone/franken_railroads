# R5 — Verified free railroad data sources (US/CA/MX)

> Provenance: subagent survey run 2026-11-27 during the franken_railroads planning session (study phase, before any planning skill). Verbatim hand-back kept as research evidence. Claims inside are the surveying agent's; they were spot-checked, not independently audited, unless the plan cites them with an audit ID.

  I verified 70 of the requested sources today, and four of them are not in the state the prior report assumed. The full catalog is below, grouped by topic, followed by the top-15 ranking, the gaps, and the sources to exclude.
  
  **Verification key:**
  - **[V]**: I loaded the page or queried the API today.
  - **[V-S]**: the site blocks automated clients (FRA railroads.dot.gov, bts.gov, several Transport Canada pages), so I confirmed current content only through today's search index.
  - **[U]**: not checked today, so it rests on prior knowledge.
  
  Unless noted, US federal data is public domain, Canadian federal data is under the Open Government Licence – Canada, and datos.gob.mx (Mexico) data is CC BY 4.0.
  
  ## Key findings
  1. **Link-level traffic density exists but is confidential.** FRA keeps an annual million-gross-tons (MGT) layer for the North American Rail Network (NARN). EPA's 2023 National Emissions Inventory rail methodology says Class I railroads let EPA use it (2022 MGT), but EPA publishes only county totals. Those county line-haul emissions are a free proxy for county-level gross ton-miles. This is the single biggest gap.
  2. **The Transport Canada weekly rail performance tables are stale.** StatCan tables 23-10-0274/0275/0276/0277 end at the week of 2023-04-01 (last release 2023-04-14), even though catalog pages show "updated 2026". I could not reach the Transportation Data and Information Hub (TDIH) portal, so where the data is published now is unconfirmed.
  3. **Canada's National Railway Network (NRWN, GeoBase) is effectively frozen.** Every provincial file on the NRCan server is dated July 25, 2019.
  4. **The CBP/BTS Border Crossing Entry Data no longer has rail-container measures.** The dataset (data.bts.gov `keg4-3bc2`) now has only "Trains" and "Train Passengers" for rail. It is current through October 2026.
  5. **HIFLD Open was taken offline on Aug 25–26, 2025.** Successors are HIFLD Next (hifld.publicenvirodata.org, [V]), a DataLumos archive, and a Source Cooperative mirror (source.coop/seerai/hifld, CC BY 4.0, [V]). Most rail layers you need are still published natively in NTAD.
  6. **The STB EP 724 consolidated workbook ends after Dec 31, 2026.** STB is moving users to its Open Data Portal (opendata.stb.gov, [V]).
  7. **Mexico now has monthly open data.** Since 2026 ATTRAPI posts monthly CSVs of tonnes and tonne-km by operator, and tonnes by main origin-destination pair.
  
  ## 1. Status of sources from the prior report
  | Source | Status today |
  |---|---|
  | NTAD NARN Lines / Nodes | [V] Updated Oct 19, 2026. 302,774 line arcs and 250,204 nodes. 34 line fields, including DIVISION, SUBDIV, BRANCH, YARDNAME, PASSNGR, STRACNET, TRACKS, NET, MILES. Max 2,000 records per query; EPSG:4326; marked "unrestricted public use". Endpoint: `services.arcgis.com/xOi1kZaI0eWDREZv/ArcGIS/rest/services/NTAD_North_American_Rail_Network_Lines/FeatureServer/0`. Per-Class I views also exist (BNSF, CN, CPKC, CSXT, NS, UP). |
  | NTAD Rail Yards | [V] 2,679 polylines (YARDNAME, RROWNER1), derived from NARN, updated Oct 19, 2026. |
  | FRA Grade Crossing Inventory (Form 71) | [V] Rows updated today. Details in §3. |
  | FRA safety Forms 54/55/57 | [V] Form 54 `85tf-25kj`, Form 57 `7wn6-i5b9` and Form 55 operational `8wvp-gjhh` on data.transportation.gov, all refreshed today. |
  | STB R-1 | [V] Excel through 2025 for BNSF, CSX, GTC, NS, SOO/KCSR, UP; data back to 1996. |
  | STB EP 724 | [V] Weekly per-carrier .xlsx through week of Nov 18, 2026. |
  | STB Public Use Waybill Sample | [V] 2024 is the latest. Revenue may be masked under 49 CFR 1244.3. |
  | STB URCS | [V] 2024 (Phase III .xlsm workbook; unit costs in XML). |
  | FAF | [V-S] FAF5.7 (June 2025). BTS announced a FAF6 benchmark release on Jul 31, 2026. faf.ornl.gov failed DNS from my client today, so use bts.gov/faf. |
  | USDA Grain Transportation Report | [V] GTR page is live. The AgTransport Socrata mirrors are under §5. |
  | NRWN | [V] Stale: files dated 2019-07-25. |
  | TC weekly (TDIH) | [V] Stale since 2023-04 in StatCan tables; current location unknown. |
  | TC grade crossings | [V-S] open.canada.ca dataset `d0f54727…`: CSV plus data dictionary, updated yearly, last update shown April 2026. |
  | StatCan carloadings | [V] 23-10-0216 through Sept 2026, released today. |
  | TSB rail occurrences | [V-S] Five CSV tables from 1983, monthly (~15th of the month). |
  | ATTRAPI Red Ferroviaria Nacional | [V] Detail in §2. |
  | Anuario Estadístico Ferroviario | [V] 2025 edition, PDF, published Nov 11, 2025 (`gob.mx/cms/uploads/attachment/file/1100990/Anuario_2025.pdf`). Archive back to 1980. |
  
  ## 2. Network geometry, topology and facilities
  
  **NARN contents in detail** [V]
  - **Mileage by line type (NET code):**
  
    | NET code | Miles |
    |---|---|
    | M | 170,343 |
    | O | 22,924 |
    | Y | 17,812 |
    | A | 11,793 |
    | X | 11,772 |
    | I | 10,489 |
    | S | 8,445 |
    | T | 5,218 |
    | F | 3,032 |
    | R | 2,823 |
  
    M (main) and Y (yard) are clear. Take the meaning of the other codes from the data dictionary; I did not confirm them.
  - **Number of tracks on main line in the US:** 114,688 mi single, 16,675 double, 768 triple, 318 quadruple.
  - **TRACKS outside main line:** 0 on about 189k arcs, i.e. not populated.
  - **STRACNET** is a field on the line layer, not a separate layer.
  - **Can support:** routable topology, owner and trackage-rights operators, subdivision names, and main-line track count.
  - **Cannot support:** sidings and switches as discrete objects, speed, signals, or density.
  
  **NTAD Rail Mileposts** (FRA/BTS) [V]
  - Service `NTAD_Rail_Mileposts`: 126,324 points, fields SUBDIV, MILEPOST, STCYFIPS, STATEAB, LAT, LON. Compiled June 2025, updated Sept 1, 2025.
  - There is no owner field, so join to NARN by subdivision and proximity.
  - This is the key to linear referencing for crossings, bridges and accidents.
  
  **NTAD Railroad Bridges** (FRA) [V]
  - 69,510 points with RROwner, Subdivision, Rail_MilePost, Bridge_Type, Design_Type, Num_Tracks, Length, GradeCrossing_ID.
  - Compiled Oct 2022. No condition or load-rating data; FRA does not inspect bridges.
  
  **NTAD Railroad Grade Crossings** [V]
  - A 242,073-point geospatial subset of Form 71, updated Oct 2026. It already carries MaximumTimetableSpeed, TotalDaylightThruTrains, TotalNighttimeThruTrains and the track counts.
  
  **NTAD Intermodal Freight Facilities – Rail TOFC/COFC** (BTS) [V]
  - 241 points with TERMINAL, RAIL_CO, EQUIPMENT (TOFC/COFC), PORT, SPLC.
  - Data dated July 2022, so expect drift.
  
  **ERDC US Freight Transload Facilities** (USACE Engineer Research and Development Center, hosted in the NTAD organization) [V]
  - `ERDC_US_Freight_Transload_Facilities/FeatureServer/22`: 9,003 points with MODE (water/rail/road transfer directions) and location fields, as of 2024.
  - Fused from USACE Master Docks, NTAD, IANA and the trade directory Bulk Transloader. It is the best free transload list. No capacity or operator information.
  
  **Other NTAD layers in the same ArcGIS organization** [V]
  - NTAD_Amtrak_Stations: 1,036 points, as of Oct 8, 2026.
  - NTAD_Amtrak_Routes.
  - NTAD_Commercial_Strategic_Seaports: 18 MARAD strategic seaports.
  - Principal Ports, hazard-exposure rail lines, and FAF network links.
  - NTAD_National_Tunnel_Inventory covers highway tunnels only. **There is no national rail tunnel inventory.**
  
  **Census TIGER/Line Rails** [V]
  - The 2026 national file `tl_2026_us_rails.zip` (33.8 MB) is live; MTFCC codes starting with "R".
  - Coarser than NARN. Useful only for reconciliation.
  
  **USGS National Transportation Dataset** [V]
  - Available through the TNM Access API (`tnmaccess.nationalmap.gov/api/v1/products`). Its rail content largely comes from federal sources, so it adds little on top of NARN.
  
  **OpenStreetMap / OpenRailwayMap** (Geofabrik regional taginfo counts, data as of 2026-11-26) [V]
  
  | Tag | US | Canada | Mexico |
  |---|---|---|---|
  | railway=switch nodes | 198,508 | 26,612 | 2,075 |
  | railway=signal nodes | 24,995 | 1,842 | 159 |
  | railway=milestone nodes | 15,734 | n/a | n/a |
  | railway=rail ways | 404,540 | 51,676 | 16,329 |
  | service=yard ways | 102,302 | 16,293 | 3,935 |
  | service=siding ways | 33,464 | 5,436 | 1,054 |
  | service=spur ways | 135,189 | 12,071 | 6,106 |
  | usage=main ways | 123,827 | 14,217 | 6,400 |
  | railway:track_ref ways | 86,592 | 538 | 72 |
  | railway=level_crossing nodes | 273,154 | 26,861 | 13,088 |
  
  - Interpretation (mine): US crossings are near-saturated (the FRA layer has 242k points). US switches and yard/siding/spur tagging are substantial and the best free source for turnout-level topology, but uneven. Signals are sparse in the US and nearly absent in Canada and Mexico.
  - The OSM wiki's "OpenRailwayMap/Tagging in North America" page documents conventions; North American signal tagging and rendering are still weak.
  - **License:** ODbL 1.0. Attribution is required. A *derivative database* that merges OSM geometry with NARN must be released under ODbL if you use it publicly. Keep OSM-derived tables separable so the NARN-only layers stay public domain.
  
  **Overture Maps transportation theme (rail segments)** [V-S]
  - Eight rail classes: standard_gauge (about 1.48M segments as of Oct 2026), narrow_gauge, light_rail, unknown, and others; about 2.86M km of rail as of April 2026. GeoParquet on S3/Azure.
  - Rail comes from OSM, so it is **ODbL**. It adds stable IDs and connectors but no rail-specific detail beyond OSM.
  
  **State DOT rail GIS** (strong examples)
  - **WSDOT Freight and Goods Transportation System (FGTS) Rail Corridors** [V]: `data.wsdot.wa.gov/arcgis/rest/services/Shared/FreightSystemData/FeatureServer/1`. Fields Owner, Operator, RailSegment, LengthMiles and FGTS tonnage tier R-1 (>5M tons/yr) through R-5. Published Dec 15, 2025. One of the few free *segment-level tonnage* sources.
  - **NCDOT RailroadTrackArc** [V-S]: quarterly (2026 Q2), owner, operator, track type, branch, begin/end milepost, in-service status.
  - **Minnesota "Rail Lines"** on gisdata.mn.gov [V-S]: file geodatabase, GeoPackage, shapefile.
  - **Iowa DOT Active/Abandoned Rail Lines** [V-S]: CC BY 4.0, modified Mar 30, 2026.
  - **Ohio DOT Strategic Freight System Railways** [V-S]: ArcGIS item.
  - State rail plans (PDF) often map FRA track class, 286K-pound car capability and carload density by short line. These must be digitized by hand [U].
  
  **HIFLD**: see Key Findings, item 5.
  
  **Canada**
  - **NRWN**: stale, 2019.
  - **Ontario Railway Network (ORWN)**: data.ontario.ca, provincially maintained [V-S].
  - **CanVec transport**: NRCan [U].
  - NARN itself covers Canadian lines, and probably fills the NRWN gap better.
  
  **Mexico — ATTRAPI Red Ferroviaria Nacional** [V]
  - Dataset `datos.gob.mx/dataset/red_ferroviaria_nacional_attrapi`, CC BY 4.0, updated Nov 5, 2026.
  - Layers (2025 vintage, posted Apr 16, 2026): vía férrea (main, auxiliary and industrial track), nodos, origen-destino, estructuras (bridges and tunnels), placa kilométrica (kilometer posts).
  - The direct zip URLs at `repodatos.atdt.gob.mx` returned HTTP 403 (Akamai) to my client. Plan on browser download or mirroring.
  - Also: the ATTRAPI "Atlas del Sistema Ferroviario Mexicano" ArcGIS Experience [V].
  
  ## 3. Track attributes: tracks, speed, class, signals, PTC
  
  **FRA Crossing Inventory, Form 71 current** [V]
  - Socrata `m2f8-22s6` (265 columns), rows updated 2026-11-27. API: `https://data.transportation.gov/resource/m2f8-22s6.json` (SODA, supports `$where`/`$select`). Bulk: `/api/v3/views/m2f8-22s6/export.csv?accessType=DOWNLOAD`.
  - Historical: `vhwz-raag`. Raw source values: `xp92-5xme`. Field reference table: `6phk-249c`. The FRA GCIS Public API at safetydata.fra.dot.gov returns single crossings only, with no history.
  - Traffic-estimation fields (API names): `totaldaylightthrutrains`, `totalnighttimethrutrains`, `totalswitchingtrains`, `totaltransittrains`, `movementsperday`, `trainsperweek`, `numberpassengertrainperday`, `maximumtimetablespeed`, `minimumspeedrangeovercrossing`, `maximumspeedrangeovercrossing`, `numberofmaintracks`, `numberofsidingtracks`, `numberofyardtracks`, `numberofindustrytracks`, `tracksignaled`, `traindetectionid1-3`, `typeoftrainservice1-6`.
  - Location and referencing fields: `railroaddivision`, `railroadsubdivision`, `branchname`, `railroadmilepostprefix/number/suffix`, `linesegment`, `nearesttimetablestation`, `crossingposition`, `revisiondate`, and owner/operator codes.
  - **Can support:** point samples of trains/day (day vs. night), timetable speed and track count along roughly 200k crossings. That is enough to interpolate segment-level train counts and speed bands.
  - **Limits:** self-reported and often stale. Filter on `revisiondate`, and cross-check against EP 724 and Form 55 train-miles.
  
  **FRA Form 54 accident data** [V]
  - 157 fields including Track Class, Track Density (gross tonnage), Method of Operation, Signalization, Maximum Speed, Train Speed, Gross Tonnage, locomotive and car counts, Subdivision and Milepost.
  - These are free, georeferenced samples of track class, density and signal method, but only where accidents happened.
  
  **STB R-1 infrastructure schedules** [V] (I extracted the BNSF 2025 workbook)
  - **700:** miles of road; second and other main tracks; passing tracks, crossovers and turnouts; way-switching and yard-switching tracks; electrified miles.
  - **702:** miles of road by state.
  - **710 / 710S:** equipment inventory and unit costs.
  - **720:** track and traffic conditions. Track-miles by density category (A ≥20M gross ton-miles per track-mile, B 5–20M, C 1–5M, D <1M, E yard, F passenger, plus potential abandonments), with average density, average running speed limit and track-miles under slow orders.
  - **755:** operating statistics. Train-miles split into unit, way and through trains; locomotive unit-miles; car-miles by car type, loaded and empty.
  - **721/722 (ties and rail laid) and the 2013 PTC supplement do not appear in the 2025 workbook.** Use earlier years for those.
  - **Use:** system-level calibration totals only.
  
  **WSDOT tonnage tiers**: above. **EPA NEI county line-haul emissions**: §7.
  
  **PTC** (FRA)
  - The per-railroad dashboard at `fra.dot.gov/app/ptc` [V] shows locomotives equipped, track segments completed, radio towers, employees trained and route miles, but only up to Q4 2018.
  - Per-railroad Quarterly PTC Progress Reports (Form F 6180.165) were posted through 2020 [V-S]. A 2014 Trains article citing AAR said Class Is would install about 28,500 wayside interface units (WIUs). Per-railroad WIU counts in the posted forms are [U].
  - Current PTC *performance* reports (Form F 6180.152) are now quarterly under 49 USC 20157(m); the §236.1029(h) rule was removed effective Jul 31, 2025. Public posting of those reports was not confirmed.
  - Good for which lines are PTC-mandated. No wayside device locations.
  
  **Signals and blocks**: no authoritative free source. Partial coverage from OSM, Form 54 "Method of Operation", and Form 71 `tracksignaled`.
  
  ## 4. Elevation and imagery (grades, curvature, clearance features)
  
  - **USGS 3DEP lidar point clouds and 1 m / 1/3″ DEMs** [V]: TNM Access API. Near-national lidar coverage in the US. Grades and vertical curves can be derived along NARN or OSM centerlines; public domain.
  - **NAIP 60 cm imagery** [U]: USDA FPAC. Use it to digitize and verify sidings, switches and yards; public domain.
  - **Canada HRDEM** [V]: `ftp.maps.canada.ca/pub/elevation/dem_mne/highresolution_hauteresolution/`, lidar-derived 1–2 m. Coverage is partial, concentrated in the south.
  - **INEGI Continuo de Elevaciones Mexicano (CEM)** [V]: `inegi.org.mx/app/geo2/elevacionesmex/`, about 15 m resolution. Coarse for grades. INEGI 1:50k topographic vectors also include rail [U].
  - **Limits:** curvature from centerlines needs sub-meter linework. NARN is 1:24k or better and too coarse, so use OSM or imagery-digitized geometry. Lidar gives grade, not superelevation.
  
  ## 5. Traffic, service and performance
  
  **STB EP 724 / Open Data Portal** [V]
  - Weekly per Class I, plus Chicago Transportation Coordination Office (CTCO) data. Metrics: train speed by train type, terminal dwell by named yard, cars online, trains held (by type and cause), cars not moved >48h, grain cars loaded and ordered, coal and grain unit-train plan vs. actual, carloads by commodity, Chicago yard counts and trains held short.
  - A new chemicals/plastics cars-held category was added under Sub-No. 5. Belt Railway of Chicago data has been reported since August 2026.
  - EP 787 service metrics (original estimated time of arrival, industry spot-and-pull) are a separate collection.
  - **Use:** yard-level dwell and system speeds to calibrate yard and line models. No segment flows.
  
  **USDA AgTransport mirrors** (agtransport.usda.gov, Socrata) [V]
  - Rail Terminal Dwell Times `9z94-b4fw`, Train Speeds `2wy9-nmz4`, Trains Held Short `iacs-9uck`, Cars On Line `grdc-x6yk`, Grain Shuttle Turns `nwye-ushu`, Coal Unit Train Loadings `5pbv-pd4d`, Rail Carloadings `tb7q-kn5i`: all updated Nov 19, 2026.
  - Also: Secondary Railcar Auction Bids `cvu8-kpyk`, rail tariff rates for grain, fertilizer and to the Mexico border, Railroad Fuel Surcharges `f883-g4tq`, and a Public Use Waybill mirror `xve5-xb56`.
  - This is a cleaner API than STB's spreadsheets.
  
  **FRA Form 55 operational data** [V]
  - `8wvp-gjhh`: monthly, by railroad × state × county. Freight Train Miles, Yard Switching Miles, Passenger Train Miles, Employee Man Hours.
  - This is the **finest free spatial volume measure**: county train-miles per railroad per month. Good for constraining segment train counts inside each county.
  
  **Amtrak and FRA host-railroad performance**
  - Amtrak Monthly Performance Reports through Sept FY2026 [V] (amtrak.com/about-amtrak/reports-documents.html).
  - Host Railroad Report Card: the Amtrak page lists 2023 as latest [V]; a CY2024 card exists in a Railway Age copy, and a monthly host report runs to June 2026 [V-S]. The metric is host-responsible delay minutes per 10,000 train-miles (998 across the six major hosts in June 2026, against a 900 target), with freight train interference as the largest category.
  - FRA "Metrics and Minimum Standards" quarterly Performance and Service Quality Reports (49 CFR 273): FY26 Q2 (Jan–Mar 2026) posted July 2026, with sections on host running time and disputed delays [V-S].
  - **Use:** route- and host-level congestion proxies on shared lines. Not segment-level.
  
  **Amtrak schedules and positions**
  - Static GTFS from content.amtrak.com [V-S]: gives scheduled passenger slots on freight lines.
  - No official realtime feed was found.
  
  **Port of Los Angeles**
  - Port Optimizer "The Signal" [V]: signal.portoptimizer.com. Inbound containers for the next three weeks, split rail vs. truck.
  - Operations page [V-S]: daily rail and on-dock dwell.
  
  **Port of Vancouver** [V-S]
  - Supply-chain visibility rail metrics and an eHub app with daily import rail footage on-dock and car supply vs. production. Built on Railinc data, so check terms before redistributing.
  
  **Port Houston, Savannah (Georgia Ports Authority)** [U]
  - Mostly press-release rail lifts; Savannah's Mason Mega Rail capacity figures. Little structured data.
  
  **Canada**
  - **StatCan tables** [V, via the WDS API]:
    - 23-10-0216 monthly carloadings (through Sept 2026).
    - 23-10-0055 / 0056 operating statistics.
    - 23-10-0057 summary statistics.
    - 23-10-0051 / 0052 track length.
    - 23-10-0053 / 0054 diesel fuel.
    - 23-10-0058 / 0059 equipment.
    - 23-10-0060 / 0061 employment.
    - 23-10-0062 origin-destination of commodities.
    - 23-10-0063 intermodal origin-destination.
    - 23-10-0045–0050 financial accounts.
    - Annual tables run through 2024 (released Apr 28, 2026).
  - **Quorum Corporation Grain Monitoring Program** (grainmonitor.ca) [V]: weekly update (Week 15 of 2026-27, dated Nov 25, 2026), monthly report and Excel data tables (October 2026), annual report (2024-25), and GMODS CSV open data. Covers car allocation, unloads at Vancouver and Prince Rupert, cycle times and vessel lineups. No explicit license.
  - **Canadian Grain Commission statistics** [U]: connection reset today.
  - **Transport Canada "Transportation in Canada 2025"** statistical addendum [V-S].
  
  **Mexico — ATTRAPI open data** [V] (gob.mx/attrapi/acciones-y-programas/datos-abiertos-441357)
  - Monthly CSVs with data dictionaries:
    - Tonnes and tonne-km by operator (Jan 2014 – Sept 2026).
    - Cars moved.
    - Foreign-trade tonnes.
    - Tonnes on the main origin-destination pairs (2024 – Sept 2026).
    - Track blockades, theft/vandalism, and accidents (siniestros).
  - Hosted on Google Drive links, which may break.
  - **SNIF** (Sistema Nacional de Indicadores Ferroviarios), editions 2018, 2020–2025 [V]: average running speed, terminal waiting time, etc. Annual PDF.
  
  ## 6. Commodity flows and demand drivers
  
  **STB Public Use Waybill Sample 2024** [V]
  - Carload sample with BEA origin/destination, STCC commodity, car type, cars, tons, distance, and revenue (may be masked).
  - **Use:** origin-destination demand matrices.
  - **Limits:** routing is not in the public file; interchange-junction detail is limited [U].
  
  **STB economic data** [V]
  - Commodity Revenue Stratification Report (7-digit STCC, 2024).
  - 2-digit STCC summary (2024).
  - **CARSSTATE-2024.xlsx**: carloads and tons across states, from 2012. Good for state-boundary flow calibration.
  - Freight Commodity Statistics, by railroad, through **2026 Q3**, .xlsx: carloads, tons and revenue by STCC.
  - Cars Loaded and Terminated (STB-54); Tare Weight; Loss & Damage.
  
  **Commodity Flow Survey 2022 public-use microdata** (Census/BTS) [V-S]
  - Released Jan 28, 2026: shipment-level records with mode, including rail and multimodal.
  
  **BTS TransBorder** [V-S]
  - Monthly through Sept 2026, by mode (rail), port, commodity (HS), US state and Canadian province / Mexican state. Rail was $16.4B in Sept 2026.
  
  **BTS Border Crossing Entry Data** [V]
  - `keg4-3bc2`, monthly by port through Oct 2026. Counts of trains and train passengers; no containers any more.
  
  **EIA**
  - **Coal Transportation Rates to the Electric Power Sector** [V]: basin-to-state rates 2008–2024; latest analysis Mar 16, 2026. Some waybill-based series stopped over STB confidentiality.
  - **EIA-923** [V]: final 2025 (released Sept 14, 2026); monthly through Sept 2026. Schedule 2 fuel receipts list primary and secondary transportation mode per delivery [U on exact field names]. This gives plant-level rail coal demand.
  - Weekly diesel prices [V], through EIA API v2.
  
  **EPA**
  - **Facility Registry Service (FRS)** and **Toxics Release Inventory (TRI) basic files** [V]: facility locations by NAICS, usable as rail-shipper candidates to link to spurs.
  - **2023 NEI rail methodology** [V] (`gaftp.epa.gov/Air/nei/2023/doc/supporting_data/nonpoint/Rail/2023_NEI_Rail_Feb_2_2026.pdf`): Class I yards as point sources (SCC 28500201) with fuel use; county line-haul totals derived from confidential FRA MGT.
  
  **USDA AgTransport**: rail tariff rates, fuel surcharges and grain movements (above).
  
  ## 7. Finance, costs, prices, labor and fleet
  
  - **STB R-1** (above) plus **URCS 2024** [V]: variable unit costs for car-mile, gross ton-mile, switching and so on. Cost function for the simulator.
  - **STB Wage Forms A & B**: through 2026 Q3, CSV per carrier [V]. Contents (hours and compensation by employee group) [U].
  - **STB monthly employment, Form C (Part 1246)** [V]: CSV per carrier, groups 100–600; train and engine crews are group 600.
  - **Railroad Retirement Board** [V-S]: average monthly railroad employment through Sept 2026; annual statistical tables.
  - **BLS Producer Price Index, line-haul railroads** (PCU482111482111 and carload/intermodal sub-indexes) [V-S, via FRED]. Since Feb 2025 BLS builds freight-rail PPIs from STB administrative data.
  - **StatCan Freight Rail Services Price Index** 18-10-0212, monthly through Nov 2026 [V].
  - **STB Quarterly Rail Fuel Surcharges** [V].
  - **Tank cars**: BTS annual tank car report [V-S]. The 2026 edition says 76% of the Class 3 flammable fleet was DOT-117/117R in 2025. data.bts.gov "Tank Car Data 2017-2021" (`gbe2-48iq`) [V]. Railway Supply Institute tank car data is largely member-only [U].
  - **EPA Locomotive Engine Certification Data** [V-S]: xlsx, model years 2007 to present, updated Nov 2025. Tier mix only, no fleet counts.
  
  ## 8. Safety
  
  - FRA Forms 54, 55a and 57 (above) [V].
  - PHMSA hazmat incident data [U].
  - NTSB investigations / docket data [U]: event-recorder-level detail for specific accidents, useful for validating train dynamics.
  - TSB rail occurrences and the TC Grade Crossings Inventory (above).
  - ATTRAPI accident and blockade CSVs (above).
  
  ## 9. Rules, dockets and research
  
  **Regulations**
  - **eCFR API** [V]: 49 CFR 213 (track classes and maximum speeds, §213.9), 214, 218, 228 (hours of service), 229, 232, 236 (signals and PTC), 237 (bridges), 240/242 (engineer and conductor certification), 273 (passenger metrics). All machine-readable and public domain.
  - **Canadian Rail Operating Rules** [V]: Transport Canada publishes the full text; a Nov 17, 2026 version is in force [V-S].
  - **GCOR**: 9th edition effective Sept 23, 2025 [V-S]. A free authoritative copy was not confirmed; Union Pacific has hosted older editions.
  - **NORAC**: free posting [U]. Treat both GCOR and NORAC as copyrighted. Model the rules; do not redistribute the text.
  
  **STB dockets** (e-Library and the dcms-external S3 host) [U on search mechanics]
  - Abandonment (AB) dockets: class exemptions certify no local traffic for 2+ years (49 CFR 1152.50); full applications carry line traffic and revenue data.
  - Merger and construction (FD) environmental impact statements give segment-level trains/day before and after, e.g. FD 36500 (CP–KCS) [U]. These are among the best free segment flow numbers.
  
  **FRA waiver dockets** on regulations.gov [V-S]
  - BNSF automated track inspection test program FRA-2018-0091; NS FRA-2019-0099; nationwide automated-track-inspection temporary waiver FRA-2025-0059 (Dec 5, 2025).
  - They carry defect-rate data for specific territories.
  
  **FRA research**
  - FRA eLibrary and ROSAP (rosap.ntl.bts.gov) [V-S]: track buckling, wheel/rail and other reports.
  - TEDS (Train Energy and Dynamics Simulator) validation reports are public. Public download of the software itself was not found; ask FRA's Office of Research, Development and Technology.
  
  **Grant programs**
  - CREATE (createprogram.org) [V]: project-level only; about 500 freight trains/day through Chicago per the AAR fact sheet.
  - CRISI/RAISE benefit-cost analyses [U]: posted by applicants, often with trains/day and delay minutes for specific segments.
  
  **Canadian Transportation Agency**
  - Interswitching [V-S]: interim 2026 rates set by Determination R-2025-197 (Nov 28, 2025); a final redetermination is pending after the Federal Court of Appeal decision 2025 FCA 184.
  - Grain maximum revenue entitlement (MRE) [V-S]: 2024-25 determination issued Dec 19, 2025. The 2026-27 price indices were announced April 2026.
  
  ## 10. Weather and hazards (all have free APIs)
  
  | Source | Status |
  |---|---|
  | NWS alerts and forecasts, `api.weather.gov` | [V] |
  | NOAA NCEI Access Data Service (daily summaries, GHCN) | [V] |
  | USGS earthquakes, FDSN event API | [V] |
  | FEMA National Flood Hazard Layer, ArcGIS MapServer | [V] |
  | NIFC WFIGS current fire perimeters, FeatureServer | [V] |
  | Canadian Wildland Fire Information System (CWFIS) | path I tried returned 404; datamart [U] |
  | Environment Canada MSC GeoMet/Datamart | [U] |
  | Mexico SMN/CONAGUA | [U] |
  
  ## 11. Top 15 free sources for the network twin and traffic calibration
  1. NTAD NARN Lines/Nodes, plus the Rail Mileposts, Rail Yards and Railroad Bridges layers.
  2. FRA Crossing Inventory, Form 71 (trains/day, speeds, tracks, milepost).
  3. OSM/OpenRailwayMap: switches, sidings, yards. ODbL, keep separable.
  4. FRA Form 55 operational data (monthly county train-miles by railroad).
  5. STB EP 724 / Open Data Portal and the AgTransport mirrors (yard dwell, speed, cars online).
  6. STB Public Use Waybill Sample plus CARSSTATE (origin-destination demand).
  7. STB R-1 (700/702/710/720/755) plus URCS (system totals and costs).
  8. USGS 3DEP lidar and NAIP (grades, curvature, siding and switch verification).
  9. FAF5.7 / FAF6 and CFS 2022 microdata (multimodal demand and forecasts).
  10. FRA Form 54 (track class, density and method of operation samples).
  11. STB Freight Commodity Statistics and Commodity Revenue Stratification Report (quarterly commodity mix by railroad).
  12. Amtrak monthly / host railroad reports, FRA Metrics & Standards, and Amtrak GTFS (congestion on shared lines).
  13. TransBorder plus Border Crossing Entry Data (cross-border rail flows by port).
  14. EPA 2023 NEI rail (county gross-ton-mile proxy, yard fuel) and WSDOT FGTS (segment tonnage tiers).
  15. ATTRAPI Red Ferroviaria Nacional plus monthly open data; for Canada, StatCan 23-10-0062/0063/0216 plus Quorum.
  
  ## 12. Biggest gaps no free source fills
  - **Segment-level traffic density (MGT) and train counts.** The FRA layer is confidential; free data gives only crossing points, county totals and state tiers.
  - **Signal locations, block layout, control method by segment** (CTC, automatic block, dark territory) and PTC wayside device locations.
  - **Authoritative siding lengths, turnout sizes and switch inventory.** OSM is partial; Canada and Mexico are sparse.
  - **Timetable speeds, permanent and temporary speed restrictions, track class by segment.** Track charts and employee timetables are not public.
  - **Train plans, blocking and trip plans, yard capacity** (bowl tracks, hump rates), crew districts and crew bases.
  - **Car-level movement and equipment data** (Railinc car location messages, UMLER equipment register). Licensed only.
  - **Clearances** (double-stack, Plate F/H) and **rail tunnel inventories**.
  - **Interchange volumes by gateway and routing.** Only in the confidential waybill; Chicago only via CTCO.
  - **Mapping of industry sidings to shippers.** Must be inferred from FRS, TRI, transload data and imagery.
  - **Current Canadian weekly service data**, which has been stale since 2023, and a maintained Canadian geometry layer, frozen since 2019.
  
  ## 13. Exclude on legal or ethical grounds
  - **Intercepted ATCS, PTC (220 MHz), end-of-train / head-of-train telemetry, or voice radio used as a data feed.** 47 USC 605 restricts divulging or using intercepted content, and the Electronic Communications Privacy Act and state laws also apply. ATCS carries live dispatch and control traffic.
  - **Self-deployed AEI tag readers along railroad right-of-way.** In 2016 the FCC fined a company $195,000 over licensing of such readers.
  - **Security Sensitive Information:**
    - Hazmat route analyses under 49 CFR 172.820.
    - Railroad commodity-flow information given to emergency responders (49 CFR 174.312 / AskRail).
    - Any SSI under 49 CFR Parts 15 and 1520.
    - HIFLD Secure and other data held under data-use agreements.
  - **The confidential STB Waybill Sample** (49 CFR 1244) and the FRA MGT layer.
  - **Proprietary material:** leaked employee timetables, track charts, special instructions; Railinc/UMLER/car location data; scraping railroad customer portals.
  - **Gray area:** the unofficial decrypted Amtrak "Track a Train" feed (Amtraker). Amtrak has blocked clients; avoid it, or keep it out of anything you redistribute.
  - **Field collection on railroad right-of-way, and drone flights over yards.** This means federal and state trespass law and FAA rules. Some states may also list rail facilities as critical infrastructure; that point is unverified.
  - **Ethical self-limit:** do not publish combined analyses that rank vulnerable bridges or chokepoints by hazmat exposure.
  
  No files were created or modified; scratch downloads went only to the session scratchpad.
agentId: aa676e6809a1fa147 (use SendMessage with to: 'aa676e6809a1fa147', summary: '<5-10 word recap>' to continue this agent)
<usage>subagent_tokens: 279171
tool_uses: 122
duration_ms: 1904358</usage>