select
	bm.tipo,
	bm.modifier_key,
	(select
		l.value
	from _localization l
	where lower(l.key) = lower(bm.modifier_key)
        or lower(l.key) = 'mod_' || lower(bm.modifier_key)
        or lower(l.key) = 'mod_monthly_' || lower(bm.modifier_key)
        or lower(l.key) = 'mod_' || lower(bm.modifier_key) || '_add'
        or lower(l.key) = 'game_concept_' || lower(bm.modifier_key)
        or lower(l.key) = lower(bm.trimmed_value)
        or lower(l.key) = 'mod_' || lower(bm.trimmed_value)
        or lower(l.key) = 'mod_monthly_' || lower(bm.trimmed_value)
        or lower(l.key) = 'mod_' || lower(bm.trimmed_value) || '_add'
        or lower(l.key) = 'game_concept_' || lower(bm.modifier_key)
	) as modifier_text,
	COALESCE(sv.value, bm.modifier_value) as modifier_value,
	bm.parameter_key,
	bm.parameter_value,
	--parameter_text,
	bm.terrain_value,
	bm.is_coastal_value,
	bm.is_riverside_value,
	bm.trade_good,
	(select
		l.value
	from _localization l
	where lower(l.key) = lower(bm.trade_good)
	) as trade_good_text,
	bm.trade_good_requirements
	--, bm.trade_good_requirements_text
from 
-- Inner query for trimmed_value to exist
(select 
	*,
	CASE
		WHEN substr(inner_bm.modifier_key, -11) = '_chance_add'
			THEN concat(substr(inner_bm.modifier_key, 1, length(inner_bm.modifier_key) - 11), '_add')
		WHEN substr(inner_bm.modifier_key, -4) = '_add'
			THEN substr(inner_bm.modifier_key, 1, length(inner_bm.modifier_key) - 4)
		WHEN inner_bm.modifier_key like '%fort_level%'
			THEN REPLACE(inner_bm.modifier_key, 'fort_level', 'holding_fort_level')
		WHEN inner_bm.modifier_key like '%cultural_head_fascination%'
			THEN REPLACE(inner_bm.modifier_key, 'cultural_head_fascination', 'cultural_fascination_innovation')    
		ELSE inner_bm.modifier_key
		END AS trimmed_value
	from _building_modifiers inner_bm
	where inner_bm.building = 'city_01'
) bm
left join _script_values sv on bm.modifier_value = sv.name
order by bm.tipo, bm.modifier_key, "modifier_value";