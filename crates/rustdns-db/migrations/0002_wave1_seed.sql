INSERT IGNORE INTO `sys_dept` (`dept_id`,`parent_id`,`ancestors`,`dept_name`) VALUES (100,0,'0','RustDNS');
INSERT IGNORE INTO `sys_role` (`role_id`,`role_name`,`role_key`,`role_sort`,`data_scope`) VALUES
(1,'超级管理员','admin',1,'1'),(2,'普通用户','common',2,'5');
INSERT IGNORE INTO `dnsr1_member_group` (`id`,`group_code`,`group_name`,`tenant_id`,`default_flag`,`discount_rate`)
VALUES (1,'DEFAULT','默认会员组',0,1,1);
INSERT IGNORE INTO `dnsr1_record_type` (`type_code`,`type_name`,`sort_order`) VALUES
('A','A',1),('AAAA','AAAA',2),('CNAME','CNAME',3),('TXT','TXT',4),
('MX','MX',5),('NS','NS',6),('SRV','SRV',7),('CAA','CAA',8);

INSERT IGNORE INTO `sys_config` (`config_name`,`config_key`,`config_value`,`config_type`) VALUES
('验证码','sys.account.captchaEnabled','true','Y'),
('允许注册','sys.account.registerUser','false','Y'),
('登录黑名单','sys.login.blackIPList','','Y'),
('首次修改密码','sys.account.initPasswordModify','0','Y'),
('密码有效天数','sys.account.passwordValidateDays','0','Y');
INSERT IGNORE INTO `dnsr1_system_config` (`config_key`,`config_value`) VALUES
('site.name','RustDNS'),('site.title','RustDNS'),('site.portalEnabled','true'),('site.portalTemplate','default');

INSERT IGNORE INTO `sys_dict_type` (`dict_type`,`dict_name`) VALUES
('sys_user_sex','用户性别'),
('sys_show_hide','显示状态'),
('sys_normal_disable','系统状态'),
('sys_job_status','任务状态'),
('sys_notice_status','公告状态'),
('sys_common_status','操作状态'),
('sys_yes_no','是否'),
('sys_notice_type','公告类型'),
('sys_oper_type','操作类型'),
('sys_job_group','任务分组');
INSERT IGNORE INTO `sys_dict_data` (`dict_type`,`dict_sort`,`dict_value`,`dict_label`) VALUES
('sys_user_sex',0,'0','男'),
('sys_user_sex',1,'1','女'),
('sys_user_sex',2,'2','未知'),
('sys_show_hide',0,'0','显示'),
('sys_show_hide',1,'1','隐藏'),
('sys_normal_disable',0,'0','正常'),
('sys_normal_disable',1,'1','停用'),
('sys_job_status',0,'0','正常'),
('sys_job_status',1,'1','暂停'),
('sys_notice_status',0,'0','正常'),
('sys_notice_status',1,'1','关闭'),
('sys_common_status',0,'0','成功'),
('sys_common_status',1,'1','失败'),
('sys_yes_no',0,'Y','是'),
('sys_yes_no',1,'N','否'),
('sys_notice_type',0,'1','通知'),
('sys_notice_type',1,'2','公告'),
('sys_oper_type',0,'0','其它'),
('sys_oper_type',1,'1','新增'),
('sys_oper_type',2,'2','修改'),
('sys_oper_type',3,'3','删除'),
('sys_oper_type',4,'4','授权'),
('sys_oper_type',5,'5','导出'),
('sys_oper_type',6,'6','导入'),
('sys_oper_type',7,'7','强退'),
('sys_oper_type',8,'8','其他操作'),
('sys_oper_type',9,'9','清空'),
('sys_job_group',0,'DEFAULT','默认'),
('sys_job_group',1,'SYSTEM','系统');

INSERT IGNORE INTO `sys_menu` (`menu_id`,`parent_id`,`order_num`,`menu_name`,`path`,`menu_type`,`component`,`query`,`perms`) VALUES
(1,0,1,'系统管理','system','M',NULL,NULL,NULL),
(100,1,2,'用户管理','user','C','system/user/index',NULL,'system:user:list'),
(101,1,3,'角色管理','role','C','system/role/index',NULL,'system:role:list'),
(102,1,4,'菜单管理','menu','C','system/menu/index',NULL,'system:menu:list'),
(103,1,5,'部门管理','dept','C','system/dept/index',NULL,'system:dept:list'),
(104,1,6,'岗位管理','post','C','system/post/index',NULL,'system:post:list'),
(105,1,7,'字典管理','dict','C','system/dict/index',NULL,'system:dict:list'),
(106,1,8,'参数设置','config','C','system/config/index',NULL,'system:config:list'),
(2,0,9,'系统监控','monitor','M',NULL,NULL,NULL),
(109,2,10,'在线用户','online','C','monitor/online/index',NULL,'monitor:online:list'),
(110,2,11,'服务监控','server','C','monitor/server/index',NULL,'monitor:server:list'),
(3090,0,11,'日志管理','logs','M',NULL,NULL,NULL),
(3092,3090,12,'操作日志','operlog','C','monitor/operlog/index',NULL,'monitor:operlog:list'),
(3093,3090,13,'登录日志','logininfor','C','monitor/logininfor/index',NULL,'monitor:logininfor:list'),
(3060,0,14,'域名管理','dns-config','M',NULL,NULL,NULL),
(3061,3060,15,'域名列表','domain-list','C','dnsr1/domain/index',NULL,'dnsr1:domain:list'),
(3070,0,18,'解析管理','record-admin','M',NULL,NULL,NULL),
(3071,3070,19,'解析记录','record-list','C','dnsr1/domain/record','{"tab":"active"}','dnsr1:domain:record:list'),
(3072,3070,20,'已删除记录','deleted-records','C','dnsr1/domain/record','{"tab":"deleted"}','dnsr1:domain:record:deleted'),
(3040,0,21,'用户管理','users','M',NULL,NULL,NULL),
(3041,3040,23,'用户列表','list','C','dnsr1/profile/index',NULL,'dnsr1:user:profile:list'),
(3081,3040,24,'会员组','member-group','C','dnsr1/member/group',NULL,'dnsr1:member:group:list'),
(3110,0,27,'消息公告','messages','M',NULL,NULL,NULL),
(3112,3110,29,'通知公告','notice','C','system/notice/index',NULL,'system:notice:list'),
(2300,0,30,'个人中心','account','M',NULL,NULL,NULL),
(2301,2300,31,'控制台','console','C','dnsr1/center/index','{"tab":"dashboard"}',NULL),
(2302,2300,32,'解析管理','records','M',NULL,NULL,NULL),
(2309,2302,33,'可用域名','domains','C','dnsr1/center/index','{"tab":"domains"}',NULL),
(2310,2302,34,'我的解析','list','C','dnsr1/center/index','{"tab":"records"}',NULL),
(2305,2300,35,'消息通知','notifications','C','dnsr1/center/index','{"tab":"message"}',NULL),
(2307,2300,36,'个人资料','profile','C','system/user/profile/index',NULL,NULL);
INSERT IGNORE INTO `sys_role_menu` (`role_id`,`menu_id`) VALUES
(2,2300),(2,2301),(2,2302),(2,2309),(2,2310),(2,2305),(2,2307);
