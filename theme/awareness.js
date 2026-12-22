// SPDX-License-Identifier: MIT OR Apache-2.0
// The notice strip under the menu bar and the notice line at the footer's end (ADR-275; the
// product system's web.md, Page anatomy). Each page carries this script right after its menu bar
// (the docs site's build writes it into every page but the print page; fusionspace.co loads it
// with a tag there), so the strip is written before the page first paints and nothing moves. It
// picks by today's date in the reader's own browser, from the rows below: nothing looks up where
// the reader is, and nothing is sent anywhere. With scripts off, neither shows.
//
// The rule (ADR-275 §1 and §2): a row shows through its window, a single day from two days
// before it through the day. A solemn row comes first; then the narrowest window (a day beats a
// week beats a month); then the window that ends first, so a day's own notice beats one for a day
// still to come; then an international row before a regional one; then the group nearest
// the project (safety, space, access, health, environment, heritage); then the table's order.
// The banner takes the first row that has a banner, the footer the first of the rest. A solemn
// banner stands alone, with nothing in the footer.
//
// Closing the strip hides that row's notice in this browser until it next comes round: its id
// and the day its window opened are kept under `fs-notice-hidden`, where the browser allows it.
// `FSNotice.pick(date)` and `FSNotice.show(date)` let the site's page check try a date in each
// month.
(function () {
  'use strict';

  // The table's rows, written by `cargo xtask awareness`: begin.
  var STALE_AFTER = '2027-12-12';
  var ROWS = [
    {"banner":"New year: re-read the NAR and Tripoli safety codes before your next launch.","footer":"New year, same codes: fly within the NAR and Tripoli safety codes.","group":"safety","id":"new-year-safety-codes","link":"https://www.tripoli.org/safety","region":["INTL"],"solemn":false,"window":{"from":[1,1],"to":[1,31]}},
    {"banner":"Jan 4 is World Braille Day. These docs aim to work with screen readers and braille.","footer":"Jan 4 is World Braille Day.","group":"access","id":"world-braille-day","link":"https://www.un.org/en/observances/list-days-weeks","region":["INTL"],"solemn":false,"window":{"day":[1,4]}},
    {"banner":"In the US, the third Monday of January honors Dr. Martin Luther King, Jr.","footer":"In the US, the third Monday of January honors Dr. King.","group":"heritage","id":"martin-luther-king-jr-birthday","link":"https://www.nps.gov/subjects/npscelebrates/mlk-day.htm","region":["US"],"solemn":false,"window":{"month":1,"nth":3,"weekday":1}},
    {"banner":"International Day of Education: every flight is a physics lesson. Start with the guide.","footer":"Jan 24 is the International Day of Education.","group":"space","id":"international-day-of-education","link":"start-here.html","region":["INTL"],"solemn":false,"window":{"day":[1,24]}},
    {"banner":"In the US, NASA's Day of Remembrance honors the Apollo 1, Challenger and Columbia crews.","footer":"NASA's Day of Remembrance, in the US. We remember the crews of Apollo 1, Challenger and Columbia.","group":"space","id":"nasa-day-of-remembrance","link":"https://www.nasa.gov/dor/","region":["US"],"solemn":true,"window":{"month":1,"nth":4,"weekday":4}},
    {"banner":"February is Black History Month in the US and Canada. Read the stories.","footer":"February is Black History Month in the US and Canada.","group":"heritage","id":"black-history-month-us-ca","link":"https://www.blackhistorymonth.gov/","region":["US","CA"],"solemn":false,"window":{"from":[2,1],"to":[2,29]}},
    {"banner":null,"footer":"Feb 2 is World Wetlands Day.","group":"environment","id":"world-wetlands-day","link":"https://www.un.org/en/observances/list-days-weeks","region":["INTL"],"solemn":false,"window":{"day":[2,2]}},
    {"banner":null,"footer":"Feb 4 is World Cancer Day.","group":"health","id":"world-cancer-day","link":"https://www.worldcancerday.org/about","region":["INTL"],"solemn":false,"window":{"day":[2,4]}},
    {"banner":"Feb 11 is the International Day of Women and Girls in Science.","footer":"Feb 11 is the International Day of Women and Girls in Science.","group":"space","id":"women-and-girls-in-science-day","link":"https://www.un.org/en/observances/women-and-girls-in-science-day","region":["INTL"],"solemn":false,"window":{"day":[2,11]}},
    {"banner":"It's Engineers Week in the US. Thank an engineer, or show a student how a rocket flies.","footer":"It's Engineers Week in the US. Thank an engineer.","group":"space","id":"engineers-week","link":"https://discovere.org/programs/engineers-week/","region":["US"],"solemn":false,"window":{"from":[2,21],"to":[2,27],"year":2027}},
    {"banner":null,"footer":"In the US, Feb 25 is Introduce a Girl to Engineering Day.","group":"space","id":"girl-day","link":"https://discovere.org/programs/girl-day/","region":["US"],"solemn":false,"window":{"day":[2,25],"year":2027}},
    {"banner":null,"footer":"In the UK, Feb 25 is Time to Talk Day. A conversation can help: see Help lines.","group":"health","id":"time-to-talk-day","link":"help.html","region":["UK"],"solemn":false,"window":{"day":[2,25],"year":2027}},
    {"banner":"March is Women's History Month in the US. Read the history.","footer":"March is Women's History Month in the US. Here's to the women who build and fly.","group":"heritage","id":"womens-history-month-us","link":"https://www.womenshistorymonth.gov/","region":["US"],"solemn":false,"window":{"from":[3,1],"to":[3,31]}},
    {"banner":"World Hearing Day: rocket motors are loud. Bring ear protection to the range.","footer":"Mar 3 is World Hearing Day. Bring ear protection to the range.","group":"health","id":"world-hearing-day","link":"https://www.who.int/campaigns/world-hearing-day/2027","region":["INTL"],"solemn":false,"window":{"day":[3,3]}},
    {"banner":"March 8 is International Women's Day. Here's to the women who build and fly.","footer":"March 8 is International Women's Day.","group":"heritage","id":"international-womens-day","link":"https://www.un.org/en/observances/list-days-weeks","region":["INTL"],"solemn":false,"window":{"day":[3,8]}},
    {"banner":"March 14 is the International Day of Mathematics. Every trajectory here is math.","footer":"March 14 is the International Day of Mathematics.","group":"space","id":"international-day-of-mathematics","link":"https://idm314.org/","region":["INTL"],"solemn":false,"window":{"day":[3,14]}},
    {"banner":"Mar 16, 1926: Robert Goddard flew the first liquid-fuel rocket, in Auburn, Massachusetts.","footer":"Mar 16, 1926: Robert Goddard flew the first liquid-fuel rocket.","group":"space","id":"goddard-first-liquid-fuel-rocket","link":"https://www.nasa.gov/dr-robert-h-goddard-american-rocketry-pioneer/","region":["INTL"],"solemn":false,"window":{"day":[3,16]}},
    {"banner":null,"footer":"March 21 is World Down Syndrome Day.","group":"health","id":"world-down-syndrome-day","link":"https://www.un.org/en/observances/list-days-weeks","region":["INTL"],"solemn":false,"window":{"day":[3,21]}},
    {"banner":null,"footer":"March 21 is the International Day of Forests.","group":"environment","id":"international-day-of-forests","link":"https://www.un.org/en/observances/list-days-weeks","region":["INTL"],"solemn":false,"window":{"day":[3,21]}},
    {"banner":null,"footer":"March 22 is World Water Day.","group":"environment","id":"world-water-day","link":"https://www.un.org/en/observances/list-days-weeks","region":["INTL"],"solemn":false,"window":{"day":[3,22]}},
    {"banner":"March 31 is Transgender Day of Visibility. Everyone is welcome here.","footer":"March 31 is Transgender Day of Visibility.","group":"heritage","id":"transgender-day-of-visibility","link":"https://www.tgvisibilityday.org/","region":["INTL"],"solemn":false,"window":{"day":[3,31]}},
    {"banner":"April is Autism Acceptance Month in the US. Clear, predictable docs help everyone.","footer":"April is Autism Acceptance Month in the US.","group":"access","id":"autism-acceptance-month","link":"https://autismacceptance.com/","region":["US"],"solemn":false,"window":{"from":[4,1],"to":[4,30]}},
    {"banner":null,"footer":"April is Global Astronomy Month.","group":"space","id":"global-astronomy-month","link":"https://astronomerswithoutborders.org/global-astronomy-month/","region":["INTL"],"solemn":false,"window":{"from":[4,1],"to":[4,30]}},
    {"banner":"Dry grass where you fly? Clear it around the pad, and check local fire danger first.","footer":"Clear dry grass around the pad, and check local fire danger.","group":"safety","id":"spring-fire-danger","link":"https://www.nar.org/content.aspx?page_id=22&club_id=114127&module_id=669234","region":["INTL"],"solemn":false,"window":{"from":[4,1],"to":[4,30]}},
    {"banner":null,"footer":"April 2 is World Autism Awareness Day.","group":"access","id":"world-autism-awareness-day","link":"https://www.un.org/en/observances/list-days-weeks","region":["INTL"],"solemn":false,"window":{"day":[4,2]}},
    {"banner":"It's International Dark Sky Week. After the last launch, look up.","footer":"It's International Dark Sky Week.","group":"space","id":"international-dark-sky-week","link":"https://darksky.org/what-we-do/events/dark-sky-week/","region":["INTL"],"solemn":false,"window":{"from":[4,5],"to":[4,11],"year":2027}},
    {"banner":null,"footer":"April 7 is World Health Day.","group":"health","id":"world-health-day","link":"https://www.un.org/en/observances/list-days-weeks","region":["INTL"],"solemn":false,"window":{"day":[4,7]}},
    {"banner":"April 12, 1961: the first human spaceflight. April 12 is the Day of Human Space Flight.","footer":"April 12 is the International Day of Human Space Flight.","group":"space","id":"human-space-flight-day","link":"https://www.un.org/en/observances/human-spaceflight-day","region":["INTL"],"solemn":false,"window":{"day":[4,12]}},
    {"banner":null,"footer":"April 12 is Yuri's Night, marking the first human spaceflight.","group":"space","id":"yuris-night","link":"https://yurisnight.net/","region":["INTL"],"solemn":false,"window":{"day":[4,12]}},
    {"banner":"Happy Earth Day. Leave the field cleaner than you found it: pick up every bit of debris.","footer":"April 22 is Earth Day. Leave the field cleaner than you found it.","group":"environment","id":"earth-day","link":"https://www.earthday.org/history/","region":["INTL"],"solemn":false,"window":{"day":[4,22]}},
    {"banner":null,"footer":"April 22 is International Mother Earth Day.","group":"environment","id":"international-mother-earth-day","link":"https://www.un.org/en/observances/list-days-weeks","region":["INTL"],"solemn":false,"window":{"day":[4,22]}},
    {"banner":"May is Mental Health Month in the US. It's okay to ask for help.","footer":"May is Mental Health Month in the US. Help is a click away: see Help lines.","group":"health","id":"mental-health-month-us","link":"help.html","region":["US"],"solemn":false,"window":{"from":[5,1],"to":[5,31]}},
    {"banner":"May is Asian/Pacific American Heritage Month in the US and Asian Heritage Month in Canada.","footer":"May: Asian/Pacific American Heritage Month in the US, Asian Heritage Month in Canada.","group":"heritage","id":"asian-heritage-month-us-ca","link":"https://asianpacificheritage.gov/","region":["US","CA"],"solemn":false,"window":{"from":[5,1],"to":[5,31]}},
    {"banner":"May is Jewish American Heritage Month in the US.","footer":"May is Jewish American Heritage Month in the US.","group":"heritage","id":"jewish-american-heritage-month","link":"https://www.jewishheritagemonth.gov/","region":["US"],"solemn":false,"window":{"from":[5,1],"to":[5,31]}},
    {"banner":"In the US, it's Wildfire Community Preparedness Day. Check fire danger before you fly.","footer":"Wildfire Community Preparedness Day in the US: check fire danger and burn bans.","group":"safety","id":"wildfire-community-preparedness-day","link":"https://www.weather.gov/safety/wildfire-ww","region":["US"],"solemn":false,"window":{"month":5,"nth":1,"weekday":6}},
    {"banner":"It's Mental Health Awareness Week in the UK. Look after yourself, and each other.","footer":"It's Mental Health Awareness Week in the UK.","group":"health","id":"mental-health-awareness-week-uk","link":"help.html","region":["UK"],"solemn":false,"window":{"from":[5,10],"to":[5,16],"year":2027}},
    {"banner":null,"footer":"May 16 is the International Day of Light.","group":"space","id":"international-day-of-light","link":"https://www.un.org/en/observances/list-days-weeks","region":["INTL"],"solemn":false,"window":{"day":[5,16]}},
    {"banner":null,"footer":"May 20 is World Bee Day.","group":"environment","id":"world-bee-day","link":"https://www.un.org/en/observances/list-days-weeks","region":["INTL"],"solemn":false,"window":{"day":[5,20]}},
    {"banner":"Global Accessibility Awareness Day: tell us where these docs get in your way.","footer":"Global Accessibility Awareness Day: tell us where the docs get in your way.","group":"access","id":"global-accessibility-awareness-day","link":"https://github.com/nrdptel/fusionspace-eridanus/issues/new/choose","region":["INTL"],"solemn":false,"window":{"month":5,"nth":3,"weekday":4}},
    {"banner":"Happy Pride Month. Everyone is welcome on this range.","footer":"June is Pride Month. Everyone is welcome here.","group":"heritage","id":"pride-month","link":"https://www.loc.gov/lgbt-pride-month/about/","region":["INTL"],"solemn":false,"window":{"from":[6,1],"to":[6,30]}},
    {"banner":null,"footer":"June is National Indigenous History Month in Canada.","group":"heritage","id":"national-indigenous-history-month","link":"https://www.rcaanc-cirnac.gc.ca/eng/1466616436543/1534874922512","region":["CA"],"solemn":false,"window":{"from":[6,1],"to":[6,30]}},
    {"banner":"June is Men's Health Month in the US. Book the checkup, and talk to someone if it's heavy.","footer":"June is Men's Health Month in the US. Book the checkup.","group":"health","id":"mens-health-month","link":"help.html","region":["US"],"solemn":false,"window":{"from":[6,1],"to":[6,30]}},
    {"banner":null,"footer":"June is PTSD Awareness Month in the US. Help is there: see Help lines.","group":"health","id":"ptsd-awareness-month","link":"help.html","region":["US"],"solemn":false,"window":{"from":[6,1],"to":[6,30]}},
    {"banner":"Hot launch day? Water, rest and shade. Know the signs of heat illness.","footer":"Hot launch day? Water, rest and shade.","group":"safety","id":"heat","link":"https://www.weather.gov/safety/heat-during","region":["INTL"],"solemn":false,"window":{"from":[6,1],"to":[7,31]}},
    {"banner":"Thunder in the area? Tripoli stops all flying for storms within 10 miles (16 km).","footer":"Storms within 10 miles (16 km)? Tripoli's code stops all flying.","group":"safety","id":"thunderstorms","link":"https://www.tripoli.org/safety","region":["INTL"],"solemn":false,"window":{"from":[6,1],"to":[6,30]}},
    {"banner":null,"footer":"June 5 is World Environment Day.","group":"environment","id":"world-environment-day","link":"https://www.un.org/en/observances/list-days-weeks","region":["INTL"],"solemn":false,"window":{"day":[6,5]}},
    {"banner":null,"footer":"June 8 is World Oceans Day.","group":"environment","id":"world-oceans-day","link":"https://www.un.org/en/observances/list-days-weeks","region":["INTL"],"solemn":false,"window":{"day":[6,8]}},
    {"banner":null,"footer":"It's Men's Health Week: book the checkup, and talk to someone if it's heavy.","group":"health","id":"mens-health-week","link":"help.html","region":["INTL"],"solemn":false,"window":{"from":[6,14],"to":[6,20],"year":2027}},
    {"banner":"June 19 is Juneteenth, a US holiday marking the end of slavery.","footer":"June 19 is Juneteenth, a US holiday.","group":"heritage","id":"juneteenth","link":"https://nmaahc.si.edu/explore/moments/juneteenth","region":["US"],"solemn":false,"window":{"day":[6,19]}},
    {"banner":"June 23 is International Women in Engineering Day. Thank you to every one of you.","footer":"June 23 is International Women in Engineering Day.","group":"space","id":"international-women-in-engineering-day","link":"https://www.inwed.org.uk/","region":["INTL"],"solemn":false,"window":{"day":[6,23]}},
    {"banner":"June 30 is International Asteroid Day, marking Tunguska, 1908. Some rocks fly back.","footer":"June 30 is International Asteroid Day.","group":"space","id":"international-asteroid-day","link":"https://www.un.org/en/observances/asteroid-day","region":["INTL"],"solemn":false,"window":{"day":[6,30]}},
    {"banner":"July is Disability Pride Month. Tell us what would make these docs easier to use.","footer":"July is Disability Pride Month. Tell us where the docs fall short.","group":"heritage","id":"disability-pride-month","link":"https://github.com/nrdptel/fusionspace-eridanus/issues/new/choose","region":["INTL"],"solemn":false,"window":{"from":[7,1],"to":[7,31]}},
    {"banner":"Fire season where you fly? Clear the pad area and use a blast deflector, as the codes say.","footer":"Fire season where you fly? Clear the pad and use a blast deflector.","group":"safety","id":"peak-fire-season","link":"https://www.nar.org/content.aspx?page_id=22&club_id=114127&module_id=669238","region":["INTL"],"solemn":false,"window":{"from":[7,1],"to":[7,31]}},
    {"banner":"July 20 is International Moon Day: Apollo 11 landed in 1969. Look up tonight.","footer":"July 20 is International Moon Day.","group":"space","id":"international-moon-day","link":"https://www.un.org/en/observances/moon-day","region":["INTL"],"solemn":false,"window":{"day":[7,20]}},
    {"banner":"Red Flag Warning where you fly in the US? Check burn bans and ask your RSO before launch.","footer":"In the US, check for Red Flag Warnings and burn bans before you launch.","group":"safety","id":"red-flag-warnings","link":"https://www.weather.gov/safety/wildfire-ww","region":["US"],"solemn":false,"window":{"from":[8,1],"to":[8,31]}},
    {"banner":null,"footer":"Aug 9 is the International Day of the World's Indigenous Peoples.","group":"heritage","id":"world-indigenous-peoples-day","link":"https://www.un.org/en/observances/list-days-weeks","region":["INTL"],"solemn":false,"window":{"day":[8,9]}},
    {"banner":"In the US, Aug 9 is Smokey Bear's birthday (1944). Keep sparks off dry grass at the pad.","footer":"Aug 9 is Smokey Bear's birthday in the US.","group":"safety","id":"smokey-bear-birthday","link":"https://www.fs.usda.gov/fs-tags/smokeys-birthday","region":["US"],"solemn":false,"window":{"day":[8,9]}},
    {"banner":"The Perseids peak this week. Stay after the last flight and look northeast.","footer":"The Perseids peak this week.","group":"space","id":"perseids","link":"https://www.amsmeteors.org/calendar/","region":["INTL"],"solemn":false,"window":{"from":[8,12],"to":[8,13],"year":2027}},
    {"banner":null,"footer":"Aug 31 is International Overdose Awareness Day.","group":"health","id":"international-overdose-awareness-day","link":"https://www.overdoseday.com/","region":["INTL"],"solemn":false,"window":{"day":[8,31]}},
    {"banner":null,"footer":"September is Suicide Prevention Awareness Month in the US. You matter. See Help lines.","group":"health","id":"suicide-prevention-awareness-month","link":"help.html","region":["US"],"solemn":true,"window":{"from":[9,1],"to":[9,30]}},
    {"banner":null,"footer":"September is National Preparedness Month in the US.","group":"safety","id":"national-preparedness-month","link":"https://www.ready.gov/september","region":["US"],"solemn":false,"window":{"from":[9,1],"to":[9,30]}},
    {"banner":"Sept 10 is World Suicide Prevention Day. If you're struggling, you can talk to someone.","footer":"Sept 10 is World Suicide Prevention Day. You can talk to someone.","group":"health","id":"world-suicide-prevention-day","link":"help.html","region":["INTL"],"solemn":true,"window":{"day":[9,10]}},
    {"banner":"Friday, Sept 10, is International Observe the Moon Night. Find an event near you.","footer":"Sept 10 is International Observe the Moon Night.","group":"space","id":"observe-the-moon-night","link":"https://science.nasa.gov/moon/observe-the-moon-night/","region":["INTL"],"solemn":false,"window":{"day":[9,10],"year":2027}},
    {"banner":"Sept 15 to Oct 15 is National Hispanic Heritage Month in the US.","footer":"National Hispanic Heritage Month in the US runs Sept 15 to Oct 15.","group":"heritage","id":"hispanic-heritage-month","link":"https://www.hispanicheritagemonth.gov/","region":["US"],"solemn":false,"window":{"from":[9,15],"to":[10,15]}},
    {"banner":"Sept 20 is World Cleanup Day: a good day to sweep your launch field for debris.","footer":"Sept 20 is World Cleanup Day.","group":"environment","id":"world-cleanup-day","link":"https://www.un.org/en/observances/cleanup-day","region":["INTL"],"solemn":false,"window":{"day":[9,20]}},
    {"banner":null,"footer":"It's the International Week of Deaf People.","group":"access","id":"international-week-of-deaf-people","link":"https://wfdeaf.org/international-week-of-deaf-people-2020/","region":["INTL"],"solemn":false,"window":{"from":[9,20],"to":[9,26],"year":2027}},
    {"banner":"Sept 23 is the International Day of Sign Languages.","footer":"Sept 23 is the International Day of Sign Languages.","group":"access","id":"international-day-of-sign-languages","link":"https://www.un.org/en/observances/list-days-weeks","region":["INTL"],"solemn":false,"window":{"day":[9,23]}},
    {"banner":null,"footer":"Sept 29 is World Heart Day.","group":"health","id":"world-heart-day","link":"https://world-heart-federation.org/world-heart-day/","region":["INTL"],"solemn":false,"window":{"day":[9,29]}},
    {"banner":"In Canada, Sept 30 is the National Day for Truth and Reconciliation. Every Child Matters.","footer":"In Canada, Sept 30 is the National Day for Truth and Reconciliation.","group":"heritage","id":"truth-and-reconciliation-day","link":"https://www.canada.ca/en/canadian-heritage/campaigns/national-day-truth-reconciliation.html","region":["CA"],"solemn":false,"window":{"day":[9,30]}},
    {"banner":"October is Women's History Month in Canada.","footer":"October is Women's History Month in Canada.","group":"heritage","id":"womens-history-month-ca","link":"https://www.canada.ca/en/women-gender-equality/commemorations-celebrations/womens-history-month.html","region":["CA"],"solemn":false,"window":{"from":[10,1],"to":[10,31]}},
    {"banner":"October is Black History Month in the UK.","footer":"October is Black History Month in the UK.","group":"heritage","id":"black-history-month-uk","link":"https://www.blackhistorymonth.org.uk/","region":["UK"],"solemn":false,"window":{"from":[10,1],"to":[10,31]}},
    {"banner":null,"footer":"October is LGBT History Month in the US.","group":"heritage","id":"lgbt-history-month-us","link":"https://www.loc.gov/lgbt-pride-month/about/","region":["US"],"solemn":false,"window":{"from":[10,1],"to":[10,31]}},
    {"banner":null,"footer":"October is National Disability Employment Awareness Month in the US.","group":"access","id":"national-disability-employment-awareness-month","link":"https://www.dol.gov/agencies/odep/initiatives/ndeam","region":["US"],"solemn":false,"window":{"from":[10,1],"to":[10,31]}},
    {"banner":"It's Fire Prevention Week in the US. Bring a fire extinguisher to every launch.","footer":"Fire Prevention Week in the US: bring an extinguisher to every launch.","group":"safety","id":"fire-prevention-week","link":"https://www.nfpa.org/events/fire-prevention-week","region":["US"],"solemn":false,"window":{"from":[10,3],"to":[10,9],"year":2027}},
    {"banner":"It's World Space Week, Oct 4–10: Sputnik flew on Oct 4, 1957.","footer":"World Space Week runs Oct 4–10.","group":"space","id":"world-space-week","link":"https://www.un.org/en/observances/world-space-week","region":["INTL"],"solemn":false,"window":{"from":[10,4],"to":[10,10]}},
    {"banner":"Oct 10 is World Mental Health Day. Take care of yourself, and check on a friend.","footer":"Oct 10 is World Mental Health Day. Check on a friend.","group":"health","id":"world-mental-health-day","link":"help.html","region":["INTL"],"solemn":false,"window":{"day":[10,10]}},
    {"banner":"Ada Lovelace Day: celebrating women in science, technology, engineering and math.","footer":"Ada Lovelace Day celebrates women in science, technology, engineering and math.","group":"space","id":"ada-lovelace-day","link":"https://findingada.com/about/when-is-ald/","region":["INTL"],"solemn":false,"window":{"month":10,"nth":2,"weekday":2}},
    {"banner":"World Sight Day: wear eye protection at the pad, and cap launch rods at eye level.","footer":"World Sight Day: wear eye protection at the pad.","group":"health","id":"world-sight-day","link":"https://www.nar.org/content.aspx?page_id=22&club_id=114127&module_id=669234","region":["INTL"],"solemn":false,"window":{"month":10,"nth":2,"weekday":4}},
    {"banner":"November is Native American Heritage Month in the US.","footer":"November is Native American Heritage Month in the US.","group":"heritage","id":"native-american-heritage-month","link":"https://www.nativeamericanheritagemonth.gov/","region":["US"],"solemn":false,"window":{"from":[11,1],"to":[11,30]}},
    {"banner":"Movember: men's health, from mental health to prostate and testicular cancer.","footer":"Movember: men's health, all month.","group":"health","id":"movember","link":"https://us.movember.com/faq","region":["INTL"],"solemn":false,"window":{"from":[11,1],"to":[11,30]}},
    {"banner":null,"footer":"Nov 10 is World Science Day for Peace and Development.","group":"space","id":"world-science-day-for-peace-and-development","link":"https://www.un.org/en/observances/list-days-weeks","region":["INTL"],"solemn":false,"window":{"day":[11,10]}},
    {"banner":"Nov 11: Remembrance Day, Armistice Day and, in the US, Veterans Day. We remember.","footer":"Nov 11: Remembrance Day, Armistice Day and, in the US, Veterans Day.","group":"heritage","id":"remembrance-armistice-veterans-day","link":"https://www.veterans.gc.ca/en/remembrance/get-involved/remembrance-day-veterans-week","region":["US","CA","UK","AU"],"solemn":true,"window":{"day":[11,11]}},
    {"banner":null,"footer":"Nov 14 is World Diabetes Day.","group":"health","id":"world-diabetes-day","link":"https://www.un.org/en/observances/list-days-weeks","region":["INTL"],"solemn":false,"window":{"day":[11,14]}},
    {"banner":"This Sunday is Remembrance Sunday in the UK. We remember.","footer":"Remembrance Sunday, in the UK. We remember.","group":"heritage","id":"remembrance-sunday","link":"https://www.britishlegion.org.uk/get-involved/remembrance/armistice-day","region":["UK"],"solemn":true,"window":{"month":11,"nth":2,"weekday":0}},
    {"banner":"Nov 20 is Transgender Day of Remembrance. We remember.","footer":"Nov 20 is Transgender Day of Remembrance. We remember.","group":"heritage","id":"transgender-day-of-remembrance","link":"help.html","region":["INTL"],"solemn":true,"window":{"day":[11,20]}},
    {"banner":"New rocket for the holidays? Start with the model rocket safety code.","footer":"New rocket? Start with the model rocket safety code.","group":"safety","id":"gift-season-first-rockets","link":"https://www.nar.org/content.aspx?page_id=22&club_id=114127&module_id=669234","region":["INTL"],"solemn":false,"window":{"from":[12,1],"to":[12,31]}},
    {"banner":"Dec 1 is World AIDS Day. Remember, and know where to get tested.","footer":"Dec 1 is World AIDS Day. We remember.","group":"health","id":"world-aids-day","link":"https://www.who.int/campaigns/world-aids-day","region":["INTL"],"solemn":true,"window":{"day":[12,1]}},
    {"banner":"Dec 3 is the International Day of Persons with Disabilities. Access is for everyone.","footer":"Dec 3 is the International Day of Persons with Disabilities.","group":"access","id":"international-day-of-persons-with-disabilities","link":"https://www.un.org/en/observances/list-days-weeks","region":["INTL"],"solemn":false,"window":{"day":[12,3]}},
    {"banner":null,"footer":"Dec 5 is World Soil Day.","group":"environment","id":"world-soil-day","link":"https://www.un.org/en/observances/list-days-weeks","region":["INTL"],"solemn":false,"window":{"day":[12,5]}},
    {"banner":null,"footer":"Dec 7 is International Civil Aviation Day.","group":"space","id":"international-civil-aviation-day","link":"https://www.un.org/en/observances/list-days-weeks","region":["INTL"],"solemn":false,"window":{"day":[12,7]}},
    {"banner":null,"footer":"Dec 11 is International Mountain Day.","group":"environment","id":"international-mountain-day","link":"https://www.un.org/en/observances/list-days-weeks","region":["INTL"],"solemn":false,"window":{"day":[12,11]}},
    {"banner":"The Geminids peak this week. Clear skies tonight? Look up.","footer":"The Geminids peak this week.","group":"space","id":"geminids","link":"https://www.amsmeteors.org/calendar/","region":["INTL"],"solemn":false,"window":{"day":[12,14],"year":2027}},
    {"banner":"Dec 17 is Wright Brothers Day in the US: the first powered flights, Kitty Hawk, 1903.","footer":"Dec 17 is Wright Brothers Day in the US.","group":"space","id":"wright-brothers-day","link":"https://www.nps.gov/wrbr/index.htm","region":["US"],"solemn":false,"window":{"day":[12,17]}},
  ];
  // The table's rows: end.

  // The table's rows, and the day after which the oldest row is a year past the day it was read
  // on its organizer's page (ADR-275 §5): from then on, nothing shows until the table is read
  // again, on either site that copies this script.
  var GROUPS = ['safety', 'space', 'access', 'health', 'environment', 'heritage'];
  var KEY = 'fs-notice-hidden';
  var DAY_MS = 86400000;
  var script = document.currentScript;
  // Where the site's own pages are: the page given on the script's tag, else the folder above
  // the script's own (`theme/`).
  var root = (script && script.getAttribute('data-root')) ||
    (script && script.src ? new URL('../', script.src).href : '');

  function dayNumber(year, month, day) {
    return Date.UTC(year, month - 1, day) / DAY_MS;
  }
  function monthDays(year, month) {
    return new Date(Date.UTC(year, month, 0)).getUTCDate();
  }
  // A month and day in `year`, a day past the month's end (February 29 in a common year) taken
  // as the month's last.
  function on(year, md) {
    return dayNumber(year, md[0], Math.min(md[1], monthDays(year, md[0])));
  }
  function nth(year, w) {
    if (w.nth > 0) {
      var first = new Date(Date.UTC(year, w.month - 1, 1)).getUTCDay();
      return dayNumber(year, w.month, 1 + (w.weekday - first + 7) % 7 + 7 * (w.nth - 1));
    }
    var days = monthDays(year, w.month);
    var last = new Date(Date.UTC(year, w.month - 1, days)).getUTCDay();
    return dayNumber(year, w.month, days - (last - w.weekday + 7) % 7);
  }
  // The row's window in `year` as [first day shown, last day shown, width in days], or null.
  function occurrence(w, year) {
    if (w.year !== undefined && w.year !== year) return null;
    if (w.day || w.nth !== undefined) {
      var day = w.day ? on(year, w.day) : nth(year, w);
      return [day - 2, day, 1];
    }
    var start = on(year, w.from);
    var crosses = w.to[0] < w.from[0] || (w.to[0] === w.from[0] && w.to[1] < w.from[1]);
    var end = on(crosses ? year + 1 : year, w.to);
    return [start, end, end - start + 1];
  }
  // The row's window holding `today` (a day number), or null.
  function current(row, today, year) {
    for (var y = year - 1; y <= year + 1; y++) {
      var o = occurrence(row.window, y);
      if (o && o[0] <= today && today <= o[1]) return o;
    }
    return null;
  }
  function rank(a, b) {
    return (b.row.solemn - a.row.solemn) ||
      (a.when[2] - b.when[2]) ||
      (a.when[1] - b.when[1]) ||
      ((a.row.region.indexOf('INTL') < 0) - (b.row.region.indexOf('INTL') < 0)) ||
      (GROUPS.indexOf(a.row.group) - GROUPS.indexOf(b.row.group)) ||
      (a.at - b.at);
  }
  // What shows on `date` (a Date, read in the reader's own time zone): the banner's and the
  // footer's rows, each with the day its window opened, or null.
  function pick(date) {
    var year = date.getFullYear();
    var today = dayNumber(year, date.getMonth() + 1, date.getDate());
    var live = [];
    var stale = STALE_AFTER.split('-').map(Number);
    if (today > dayNumber(stale[0], stale[1], stale[2])) return { banner: null, footer: null };
    ROWS.forEach(function (row, at) {
      var when = current(row, today, year);
      if (when) live.push({ row: row, when: when, at: at });
    });
    live.sort(rank);
    var banner = null;
    for (var i = 0; i < live.length; i++) {
      if (live[i].row.banner) { banner = live[i]; break; }
    }
    var footer = null;
    if (!(banner && banner.row.solemn)) {
      for (var j = 0; j < live.length; j++) {
        if (live[j] !== banner) { footer = live[j]; break; }
      }
    }
    var out = function (item) {
      if (!item) return null;
      var opened = new Date(item.when[0] * DAY_MS).toISOString().slice(0, 10);
      return { id: item.row.id, opened: opened, row: item.row };
    };
    return { banner: out(banner), footer: out(footer) };
  }

  function hidden() {
    try {
      var kept = JSON.parse(localStorage.getItem(KEY));
      return Array.isArray(kept) ? kept : [];
    } catch (e) { return []; }
  }
  function hide(mark) {
    try {
      var kept = hidden().filter(function (m) { return m !== mark; });
      kept.push(mark);
      localStorage.setItem(KEY, JSON.stringify(kept.slice(-24)));
    } catch (e) { /* kept for this page only */ }
  }
  function href(link) {
    return /^https:\/\//.test(link) ? link : root + link;
  }
  function anchor(text, link) {
    var a = document.createElement('a');
    a.href = href(link);
    a.textContent = text;
    return a;
  }

  function strip(item) {
    var aside = document.createElement('aside');
    aside.className = 'fs-notice';
    aside.id = 'fs-notice';
    aside.setAttribute('aria-label', 'Notice');
    aside.setAttribute('data-row', item.id);
    var inner = document.createElement('div');
    inner.className = 'fs-notice-in';
    var text = document.createElement('p');
    text.className = 'fs-notice-text';
    text.appendChild(anchor(item.row.banner, item.row.link));
    var close = document.createElement('button');
    close.type = 'button';
    close.className = 'fs-notice-close';
    close.setAttribute('aria-label', 'Hide this notice');
    // The product system's close icon (`product/icons/close.svg`).
    close.innerHTML = '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" ' +
      'stroke-width="1.5" stroke-linecap="square" stroke-linejoin="miter" aria-hidden="true" ' +
      'focusable="false"><path d="M5.5 5.5 L18.5 18.5"/><path d="M18.5 5.5 L5.5 18.5"/></svg>';
    var mark = item.id + '@' + item.opened;
    close.addEventListener('click', function () {
      hide(mark);
      aside.remove();
    });
    inner.appendChild(text);
    inner.appendChild(close);
    aside.appendChild(inner);
    return aside;
  }

  function line(item) {
    var span = document.createElement('span');
    span.className = 'fs-foot-notice';
    span.id = 'fs-foot-notice';
    span.setAttribute('data-row', item.id);
    span.appendChild(anchor(item.row.footer, item.row.link));
    return span;
  }

  // Where the strip goes: after the element before this script's tag (the menu bar, or the block
  // that holds the header), kept from the first call.
  var home = null;
  // Writes the strip after `place` (the first call's, unless given) and the line at the end of
  // the footer for `date`, replacing what an earlier call wrote.
  function show(date, place) {
    var chosen = pick(date);
    var old = document.getElementById('fs-notice');
    home = place || home;
    var after = home || document.getElementById('mdbook-menu-bar') || document.querySelector('header');
    if (old) old.remove();
    var b = chosen.banner;
    if (b && hidden().indexOf(b.id + '@' + b.opened) < 0 && after) {
      after.insertAdjacentElement('afterend', strip(b));
    }
    var put = function () {
      var oldLine = document.getElementById('fs-foot-notice');
      if (oldLine) oldLine.remove();
      var foot = document.querySelector('.fs-foot');
      if (chosen.footer && foot) foot.appendChild(line(chosen.footer));
    };
    if (document.readyState === 'loading') {
      document.addEventListener('DOMContentLoaded', put, { once: true });
    } else {
      put();
    }
    return chosen;
  }

  window.FSNotice = { pick: pick, show: show, rows: ROWS, staleAfter: STALE_AFTER };
  if (script) show(new Date(), script.previousElementSibling);
})();
