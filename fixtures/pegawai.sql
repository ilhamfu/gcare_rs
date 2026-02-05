
insert into person (name,birthdate,identity_number,sex,id) values
('dr. H. Amirsyah, M.Kes','1958-8-26','1871022608580004','m',1),
('Sri Handayani, S.E','1976-6-17','1801045706760006','f',2),
('dr. Zelvi Ninaprilia','1992-12-19','1809015912920001','f',3),
('dr. Franz Sinatra Yoga, M.Bmd','1990-10-01','1706010110900001','m',4),
('Tri Sundari, Amd. Kep','1977-11-29','1809016911770004','f',5),
('Mei Syaroh, Amd','1983-5-08','1871014805830009','f',6),
('Muhammad Fauzi, S.Ds','1992-3-30','64720053003920001','m',7),
('Ria Wahyuningsih, S.Pd','1994-7-13','1802045307940004','f',8),
('Gladish Pretirose, S.M, MKM','1995-12-08','1809014812950001','f',9),
('Fatwa Nurmala Sari, S.AN','1996-9-07','1802044907960001','f',10),
('Devi Alfiana, Amd.Keb','1992-8-27','1809016708920002','f',11),
('Maya Oktaviani, Amd.Kep','1991-10-08','1809014810910002','f',12),
('Retno Syafitri, S.Pd','1996-2-21','1809016102960004','f',13);

insert into employee (person_id,code,department_id) values
(1,'GMC: 1958.0618.001',1),
(2,'GMC: 1976.0318.002',1),
(3,'GMC: 1992.0318.003',1),
(4,'GMC: 1990.0716.034',1),
(5,'GMC: 1977.0115.005',1),
(6,'GMC: 1983.0115.006',1),
(7,'GMC: 1992.0320.119',1),
(8,'GMC: 1994.0517.008',1),
(9,'GMC: 1995.0718.009',1),
(10,'GMC: 1996.0321.149',1),
(11,'GMC: 1992.0115.185',1),
(12,'GMC: 1991.1119.055',1),
(13,'GMC: 1996.0422.168',1);

select setval('person_id_seq',max(id)) from person
