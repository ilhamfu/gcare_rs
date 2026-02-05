select
    emp.person_id as employee__person_id,
    emp.code as employee__code,
    emp.supervisor_id as employee__supervisor_id,
    emp.created_at as employee__created_at,
    emp.updated_at as employee__updated_at,
    emp_dep.id as employee_department__id,
    emp_dep.code as employee_department__code,
    emp_dep.name as employee_department__name,
    emp_psn.id as employee_person__id,
    emp_psn.name as employee_person__name,
    emp_psn.identity_number as employee_person__identity_number,
    emp_psn.sex as employee_person__sex,
    emp_psn.birthdate as employee_person__birthdate,
    emp_usr.id as employee_user__id,
    emp_usr.username as employee_user__username,
    emp_usr.person_id as employee_user__person_id, 
    emp_usr.hashed_password as employee_user__hashed_password,
    emp_usr.created_at as employee_user__created_at,
    emp_usr.updated_at as employee_user__updated_at, 
    emr.request_token as emr__request_token,
    emr.user_id as emr__user_id,
    emr.employee_id as emr__employee_id,
    emr.requested_at as emr__requested_at,
    emr.accepted as emr__accepted,
    emr.validated_at as emr__validated_at,
    emr.validated_by_id as emr__validated_by_id,
    emr_usr.id as emr_ussr__id,
    emr_usr.username as emr_ussr__username,
    emr_usr.person_id as emr_ussr__person_id, 
    emr_usr.hashed_password as emr_ussr__hashed_password,
    emr_usr.created_at as emr_ussr__created_at,
    emr_usr.updated_at as emr_ussr__updated_at
from employee emp
inner join department emp_dep on emp_dep.id = emp.department_id 
inner join person emp_psn on emp_psn.id = emp.person_id
left join users emp_usr on emp_usr.person_id = emp_psn.id
left join employee_mapping_request emr on emr.employee_id = emp.person_id
left join users emr_usr on emr_usr.id = emr.user_id
where 1 = 1
