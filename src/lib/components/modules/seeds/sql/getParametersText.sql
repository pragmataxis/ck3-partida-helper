select * from
(
select
	lg.value as "grupo",
	dp.parameter as "parameter_key",
	ldoc.value as 'parameter_text'
from _doctrine_parameters dp
left join _localization lg on dp.grupo || '_name' = lg.key
left join _localization ldoc on dp.doctrine || '_name' = ldoc.key

UNION ALL

select 'tenet', tp.parameter, l.value from _tenet_parameters tp
left join _localization l on tp.tenet || '_name' = l.key

UNION ALL

select lt.value, pp.parameter, lpil.value from _pillar_parameters pp
left join _localization lt on 'game_concept_' || pp.tipo = lt.key
left join _localization lpil on pp.pillar || '_name' = lpil.key

UNION ALL

select 'innovation', ip.parameter, l.value from _innovation_parameters ip
left join _localization l on ip.innovation = l.key

UNION ALL

select 'tradition', tp.parameter, l.value from _tradition_parameters tp
left join _localization l on tp.tradition || '_name' = l.key

UNION ALL

select 'government', gf.flag, l.value from _government_flags gf
left join _localization l on gf.government = l.key

UNION ALL

-- substr -1 es el nivel del legacy
select 'dynasty perk', dlp.perk, l.value || ' (' || substr(dlp.perk, -1) || ')' from _dynasty_legacy_perks dlp
left join _localization l on dlp.legacy_track || '_name' = l.key

UNION ALL

select 'trade good', tgs.trade_good, l.value from(
	select parameter_value as "trade_good" from _building_modifiers
	where parameter_value like 'trade_good%'
	group by parameter_value

	UNION --only distinct trade goods

	select trade_good from _building_modifiers
	where trade_good is not null
	group by trade_good
) as tgs
left join _localization l
on l.key = tgs.trade_good
)