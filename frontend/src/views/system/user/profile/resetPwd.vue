<template>
  <el-form ref="form" :model="user" :rules="rules" label-width="80px">
    <el-form-item label="旧密码" prop="oldPassword">
      <el-input
        v-model="user.oldPassword"
        placeholder="请输入旧密码"
        type="password"
        v-autofill="{ name: 'profile-old-password', autocomplete: 'current-password', ignore: false }"
        show-password
      />
    </el-form-item>
    <el-form-item label="新密码" prop="newPassword">
      <el-input
        v-model="user.newPassword"
        placeholder="请输入新密码"
        type="password"
        v-autofill="{ name: 'profile-new-password', autocomplete: 'new-password', ignore: false }"
        show-password
      />
    </el-form-item>
    <el-form-item label="确认密码" prop="confirmPassword">
      <el-input
        v-model="user.confirmPassword"
        placeholder="请确认新密码"
        type="password"
        v-autofill="{ name: 'profile-confirm-password', autocomplete: 'new-password', ignore: false }"
        show-password
      />
    </el-form-item>
    <el-form-item v-if="emailVerifyRequired" label="邮箱验证码" prop="emailCode">
      <el-input
        v-model="user.emailCode"
        placeholder="请输入邮箱验证码"
        maxlength="6"
        v-autofill="{ name: 'profile-email-code', autocomplete: 'off', ignore: false }"
      >
        <el-button slot="append" :loading="codeSending" :disabled="codeCountdown > 0" @click="sendEmailCode">{{ codeButtonText }}</el-button>
      </el-input>
      <div class="form-tip">{{ emailCodeTip }}</div>
    </el-form-item>
    <el-form-item>
      <el-button type="primary" size="mini" @click="submit">保存</el-button>
      <el-button type="danger" size="mini" @click="close">关闭</el-button>
    </el-form-item>
  </el-form>
</template>

<script>
import { updateUserPwd, sendProfileEmailCode } from "@/api/system/user"

export default {
  props: {
    emailVerifyRequired: {
      type: Boolean,
      default: false
    },
    mailEmailSuffixTip: {
      type: String,
      default: ""
    }
  },
  data() {
    const equalToPassword = (rule, value, callback) => {
      if (this.user.newPassword !== value) {
        callback(new Error("两次输入的密码不一致"))
      } else {
        callback()
      }
    }
    const validateEmailCode = (rule, value, callback) => {
      if (this.emailVerifyRequired && !value) {
        callback(new Error("邮箱验证码不能为空"))
      } else {
        callback()
      }
    }
    return {
      user: {
        oldPassword: undefined,
        newPassword: undefined,
        confirmPassword: undefined,
        emailCode: undefined
      },
      codeSending: false,
      codeCountdown: 0,
      codeTimer: null,
      // 表单校验
      rules: {
        oldPassword: [
          { required: true, message: "旧密码不能为空", trigger: "blur" }
        ],
        newPassword: [
          { required: true, message: "新密码不能为空", trigger: "blur" },
          { min: 6, max: 20, message: "长度在 6 到 20 个字符", trigger: "blur" },
          { pattern: /^[^<>"'|\\]+$/, message: "不能包含非法字符：< > \" ' \\\ |", trigger: "blur" }
        ],
        confirmPassword: [
          { required: true, message: "确认密码不能为空", trigger: "blur" },
          { required: true, validator: equalToPassword, trigger: "blur" }
        ],
        emailCode: [
          { validator: validateEmailCode, trigger: "blur" }
        ]
      }
    }
  },
  computed: {
    codeButtonText() {
      return this.codeCountdown > 0 ? `${this.codeCountdown}s` : "发送验证码"
    },
    emailCodeTip() {
      const base = "修改密码需要验证当前账号绑定邮箱。"
      return this.mailEmailSuffixTip ? base + this.mailEmailSuffixTip : base
    }
  },
  beforeDestroy() {
    this.clearCodeTimer()
  },
  methods: {
    sendEmailCode() {
      this.codeSending = true
      sendProfileEmailCode({ scene: "password" }).then(() => {
        this.$modal.msgSuccess("验证码已发送，请查收邮箱")
        this.startCodeCountdown()
      }).finally(() => {
        this.codeSending = false
      })
    },
    startCodeCountdown() {
      this.clearCodeTimer()
      this.codeCountdown = 60
      this.codeTimer = setInterval(() => {
        this.codeCountdown -= 1
        if (this.codeCountdown <= 0) {
          this.clearCodeTimer()
        }
      }, 1000)
    },
    clearCodeTimer() {
      if (this.codeTimer) {
        clearInterval(this.codeTimer)
        this.codeTimer = null
      }
      if (this.codeCountdown < 0) {
        this.codeCountdown = 0
      }
    },
    submit() {
      this.$refs["form"].validate(valid => {
        if (valid) {
          updateUserPwd(this.user.oldPassword, this.user.newPassword, this.user.emailCode).then(() => {
            this.$modal.msgSuccess("修改成功")
            this.user.oldPassword = undefined
            this.user.newPassword = undefined
            this.user.confirmPassword = undefined
            this.user.emailCode = undefined
          })
        }
      })
    },
    close() {
      this.$tab.closePage()
    }
  }
}
</script>

<style scoped>
.form-tip {
  margin-top: 6px;
  color: var(--brand-muted);
  font-size: 12px;
  line-height: 18px;
}
</style>
