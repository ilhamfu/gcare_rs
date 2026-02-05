alter table users drop constraint fk__users__person; 
alter table employee drop constraint fk__employee__department; 
alter table patient drop constraint fk__patient__person; 
alter table session drop constraint fk__session__users;
alter table medical_checkup drop constraint fk__medical_checkup__patient; 
alter table education_initial_study drop constraint fk__education_initial_study__medical_checkup; 
alter table education_initial_study drop constraint fk__education_initial_study__employee__educator; 
alter table mc_education drop constraint fk__mc_education__medical_record; 
alter table mc_education drop constraint fk__mc_education__employee__educator; 
alter table mc_education drop constraint fk__mc_education__employee__verifier; 

drop table person;
drop table users ;
drop table department;
drop table employee;
drop table patient;
drop table medical_checkup;
drop table education_initial_study;
drop table mc_education;
drop table mc_education_template;

drop type enum_person_sex ;
drop type enum_education_recipient ;
drop type enum_education_method ;
drop type enum_education_recipient_education ;
drop type enum_education_recipient_language ;
drop type enum_education_recipient_living_place ;
drop type enum_education_recipient_religion ;
drop type enum_education_media ;

