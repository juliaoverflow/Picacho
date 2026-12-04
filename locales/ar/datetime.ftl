# Picacho in Arabic: a community translation of locales/en/datetime.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

datetime-type-a-time-tmrw-at-6 = اكتب وقتًا: غدًا الساعة 6، الجمعة القادمة 9 صباحًا، بعد ساعتين…
datetime-the-first-time-of-a-repeating = { $when } · أول مرة في وقت متكرر ({ $repeat })
datetime-not-a-time-picacho-can-read = ليس وقتًا يستطيع Picacho قراءته. جرّب «غدًا الساعة 6».
datetime-choose-a-time-in-the-future = اختر وقتًا في المستقبل.
datetime-that-time-doesnt-exist-here-the = هذا الوقت غير موجود هنا (بسبب تغيير الساعة). اختر وقتًا آخر.
datetime-mo = اثن
datetime-tu = ثل
datetime-we = أرب
datetime-th = خم
datetime-fr = جمع
datetime-sa = سبت
datetime-su = أحد
datetime-cancel = إلغاء
datetime-repeat = { $unit ->
        [minute] { $interval ->
            [1] كل دقيقة
           *[other] كل { $interval } دقائق
        }
        [hour] { $interval ->
            [1] كل ساعة
           *[other] كل { $interval } ساعات
        }
        [day] { $interval ->
            [1] كل يوم
           *[other] كل { $interval } أيام
        }
        [week] { $interval ->
            [1] كل أسبوع
           *[other] كل { $interval } أسابيع
        }
        [month] { $interval ->
            [1] كل شهر
           *[other] كل { $interval } أشهر
        }
       *[year] { $interval ->
            [1] كل سنة
           *[other] كل { $interval } سنوات
        }
    }
datetime-repeat-on-days = { $repeat } في { $days }
