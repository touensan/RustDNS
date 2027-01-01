UPDATE `sys_menu` SET `menu_name`='站点配置' WHERE `menu_id`=3206 AND `component`='dnsr1/config/site' AND `menu_name`='支付配置';
INSERT IGNORE INTO `sys_menu` (`menu_id`,`parent_id`,`order_num`,`menu_name`,`path`,`menu_type`,`component`,`query`,`perms`) VALUES
(3300,0,41,'站点运营','operations','M',NULL,NULL,NULL),
(3301,3300,1,'门户与文章','seo','C','dnsr1/seo/index',NULL,'dnsr1:seo:site:list'),
(3302,2,12,'定时任务','job','C','monitor/job/index',NULL,'monitor:job:list');
