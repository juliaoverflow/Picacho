# src/display/calendar_views.rs and nearby views.

calendar-views-last = Last

calendar-views-mon = Mon

calendar-views-tue = Tue

calendar-views-wed = Wed

calendar-views-thu = Thu

calendar-views-fri = Fri

calendar-views-sat = Sat

calendar-views-sun = Sun

calendar-views-day = Day

calendar-views-weekday = Weekday

calendar-views-weekend-day = Weekend day

calendar-views-15-or-1-for-last-day = 15 (or -1 for last day)

calendar-views-say-how-many-times-it-repeats = Say how many times it repeats

calendar-views-type-the-last-date-as-2027 = Type the last date as 2027-06-30

calendar-views-type-day-numbers-from-1-to = Type day numbers from 1 to 31 (or -1 for the last day)

calendar-views-custom-repeat = Custom repeat…

calendar-views-daily = Daily

calendar-views-weekly = Weekly

calendar-views-monthly = Monthly

calendar-views-yearly = Yearly

calendar-views-on-day-of-month = On day of month

calendar-views-on-the-nth-weekday = On the Nth weekday

calendar-views-never = Never

calendar-views-after-a-number-of-times = After a number of times

calendar-views-on-a-date = On a date

calendar-views-repeats = Repeats

calendar-views-every = Every

calendar-views-on = On

calendar-views-in = In

calendar-views-day-s = Day(s)

calendar-views-ends = Ends

# The calendar system a custom repeat counts months and days in (RFC 7529).
calendar-views-calendar-system = Calendar

calendar-views-calendar-name = { $calendar ->
    [gregorian] Gregorian
    [chinese] Chinese
    [dangi] Korean
    [hebrew] Hebrew
    [islamic-civil] Islamic
    [islamic-umalqura] Islamic (Umm al-Qura)
    [persian] Persian
    [ethiopic] Ethiopian
    [coptic] Coptic
    [indian] Indian
    [julian] Julian
   *[other] { $calendar }
}

# Month numbers of another calendar system; 5L is leap month 5 (Adar I).
calendar-views-month-numbers-hint = 5, or 5L for a leap month

calendar-views-type-month-numbers = Type month numbers, such as 5 or 5L

# What a custom repeat does in a year without its date (29 February).
calendar-views-when-the-date-doesnt-exist = When the date doesn't exist

calendar-views-skip-it = Skip it

calendar-views-day-before = Day before

calendar-views-day-after = Day after

calendar-views-use-this-repeat = Use This Repeat

calendar-views-cancel = Cancel

calendar-views-agenda = Agenda

calendar-views-week = Week

calendar-views-month = Month

calendar-views-multi-week = 4 Weeks

calendar-views-year = Year

calendar-views-by-calendar = By Calendar

calendar-views-today = Today

calendar-views-more = { $more } more

calendar-views-all-day = All day

calendar-views-calendar = Calendar

calendar-views-contacts = Contacts
calendar-views-tasks = Tasks

calendar-views-back-to-mail = @Back to mail

# Months, short.
calendar-views-jan = Jan

calendar-views-feb = Feb

calendar-views-mar = Mar

calendar-views-apr = Apr

calendar-views-may = May

calendar-views-jun = Jun

calendar-views-jul = Jul

calendar-views-aug = Aug

calendar-views-sep = Sep

calendar-views-oct = Oct

calendar-views-nov = Nov

calendar-views-dec = Dec

calendar-views-first = 1st

calendar-views-second = 2nd

calendar-views-third = 3rd

calendar-views-fourth = 4th

calendar-views-day-with-events = { $count ->
        [one] { $day }, 1 event
       *[other] { $day }, { $count } events
    }

## The calendar's toolbar and agenda.

calendar-views-previous = Previous
calendar-views-next = Next
calendar-views-tomorrow = Tomorrow
calendar-views-calendar-settings = Calendar settings
calendar-views-done = Done
calendar-views-connect-a-calendar = Connect a calendar

calendar-views-calendars-shown = Calendars shown
calendar-views-print = Print

## Events dragged to another time or day.

calendar-views-event-moved = Event moved
calendar-views-event-moved-and-told = { $n ->
        [one] Event moved, and 1 guest was told
       *[other] Event moved, and { $n } guests were told
    }

## Focus time blocked out for emails and tasks (time_blocks.rs).

# A focus block's title in the calendar. $title: the email's subject or the
# task's name
calendar-views-focus-on = Focus: { $title }
# A focus block's notes, for an email. $from: who sent it; $when: its date
calendar-views-focus-from-email = Focus time for an email from { $from }, { $when }.
# A focus block's notes, for a task. $task: the task's name
calendar-views-focus-for-task = Focus time for the task “{ $task }”.
calendar-views-focus-too-far = Focus time can only be blocked out within five years from now.
# After blocking out time. $when: the day and time the first block starts
calendar-views-focus-added = { $count ->
        [one] Focus time blocked out, { $when }
       *[other] { $count } focus blocks blocked out, from { $when }
    }
calendar-views-focus-gone = That email or task isn’t here anymore.
calendar-views-no-free-time = There’s no free time in your working hours in the next two weeks.
calendar-views-no-calendar-for-focus = Connect a calendar you can add events to, to block out time.
calendar-views-task-gone = That task is done or no longer there.
# The event editor's button, for a focus block of a task
calendar-views-open-task = Open Task
# The message menu's entry
calendar-views-block-time = Block Out Time for This
# A button beside an email or task in the planner and the Tasks view.
# $title: its subject or name
calendar-views-block-time-for = Block out time for { $title }
# Under an email or task in the planner. $when: when its focus time starts
calendar-views-blocked = Blocked out { $when }

## The planner beside the calendar's grids.

# The toolbar's switch showing the planner
calendar-views-plan = Plan
calendar-views-plan-tip = Emails and tasks to block out time for
# The planner's heading
calendar-views-to-schedule = To Schedule
calendar-views-plan-mail = Flagged and unread
calendar-views-plan-hint = Drag an email or a task onto the calendar to block out focus time for it.
calendar-views-plan-hint-touch = Tap the calendar beside an email or a task to block out focus time for it.
calendar-views-plan-empty = Nothing to schedule: flag an email or add a task.
calendar-views-refresh-planner = Refresh
calendar-views-hide-planner = Hide the planner

## The second time zone beside the Day and Week grids' hours.

calendar-views-time-zones = Time zones
calendar-views-second-zone = Second time zone
calendar-views-second-zone-hint = A city or a zone, like Tokyo or Europe/Berlin
calendar-views-second-zone-unknown = That time zone isn’t known. Type a city like Tokyo or a zone like Asia/Tokyo.
# $zone: the city, its short name and its offset from UTC
calendar-views-second-zone-shown = Showing { $zone } beside your hours.
calendar-views-show-zone = Show
calendar-views-remove-zone = Remove
# On hover over the second zone's name, where daylight saving starts or
# ends in either zone during the days shown. $day: the day it changes;
# $shown: the day whose hours the ruler shows
calendar-views-zone-changes = The time difference changes on { $day }; the hours beside are { $shown }’s.

# The Day and Week grids: the time to get to an event, above it. $minutes: a number
calendar-views-travel = { $minutes } min travel
