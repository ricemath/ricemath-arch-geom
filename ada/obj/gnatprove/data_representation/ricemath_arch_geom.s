	.file	"ricemath_arch_geom.adb"
	.text
	.align 2
	.globl	ricemath_arch_geom__errorD2
	.type	ricemath_arch_geom__errorD2, @function
ricemath_arch_geom__errorD2:
.LFB2:
	.cfi_startproc
	cmpb	$1, %dil
	setne	%al
	ret
	.cfi_endproc
.LFE2:
	.size	ricemath_arch_geom__errorD2, .-ricemath_arch_geom__errorD2
	.align 2
	.globl	ricemath_arch_geom__errorEQ
	.type	ricemath_arch_geom__errorEQ, @function
ricemath_arch_geom__errorEQ:
.LFB3:
	.cfi_startproc
	movq	%rsi, %rax
	movzbl	(%rdi), %edx
	cmpb	%dl, (%rsi)
	je	.L3
.L5:
	movl	$0, %ecx
.L2:
	movl	%ecx, %eax
	ret
.L3:
	movl	$1, %ecx
	testb	$-3, %dl
	je	.L2
	movl	4(%rsi), %ecx
	cmpl	%ecx, 4(%rdi)
	jne	.L5
	movl	8(%rsi), %ecx
	cmpl	%ecx, 8(%rdi)
	jne	.L5
	movq	12(%rdi), %rdx
	xorq	12(%rsi), %rdx
	movq	20(%rdi), %rcx
	xorq	20(%rsi), %rcx
	orq	%rcx, %rdx
	je	.L11
.L6:
	movl	$1, %edx
.L7:
	testl	%edx, %edx
	jne	.L5
	leaq	76(%rax), %rsi
	movq	76(%rdi), %rdx
	xorq	76(%rax), %rdx
	movq	84(%rdi), %rcx
	xorq	84(%rax), %rcx
	orq	%rcx, %rdx
	je	.L12
.L8:
	movl	$1, %eax
.L9:
	testl	%eax, %eax
	sete	%cl
	jmp	.L2
.L11:
	movq	28(%rdi), %rdx
	xorq	28(%rsi), %rdx
	movq	36(%rdi), %rcx
	xorq	36(%rsi), %rcx
	orq	%rcx, %rdx
	jne	.L6
	movq	44(%rdi), %rdx
	xorq	44(%rsi), %rdx
	movq	52(%rdi), %rcx
	xorq	52(%rsi), %rcx
	orq	%rcx, %rdx
	jne	.L6
	movq	60(%rdi), %rdx
	xorq	60(%rsi), %rdx
	movq	68(%rdi), %rcx
	xorq	68(%rsi), %rcx
	orq	%rcx, %rdx
	movl	$0, %edx
	jne	.L6
	jmp	.L7
.L12:
	movq	92(%rdi), %rax
	xorq	16(%rsi), %rax
	movq	100(%rdi), %rdx
	xorq	24(%rsi), %rdx
	orq	%rdx, %rax
	jne	.L8
	movq	108(%rdi), %rax
	xorq	32(%rsi), %rax
	movq	116(%rdi), %rdx
	xorq	40(%rsi), %rdx
	orq	%rdx, %rax
	jne	.L8
	movq	124(%rdi), %rax
	xorq	48(%rsi), %rax
	movq	132(%rdi), %rdx
	xorq	56(%rsi), %rdx
	orq	%rdx, %rax
	movl	$0, %eax
	jne	.L8
	jmp	.L9
	.cfi_endproc
.LFE3:
	.size	ricemath_arch_geom__errorEQ, .-ricemath_arch_geom__errorEQ
	.align 2
	.globl	ricemath_arch_geom__errorIP
	.type	ricemath_arch_geom__errorIP, @function
ricemath_arch_geom__errorIP:
.LFB4:
	.cfi_startproc
	movb	%sil, (%rdi)
	testb	$-3, %sil
	je	.L13
	movl	$0, 4(%rdi)
	movl	$0, 8(%rdi)
	movabsq	$2314885530818453536, %rax
	movq	%rax, 12(%rdi)
	movq	%rax, 20(%rdi)
	movq	%rax, 28(%rdi)
	movq	%rax, 36(%rdi)
	movq	%rax, 44(%rdi)
	movq	%rax, 52(%rdi)
	movq	%rax, 60(%rdi)
	movq	%rax, 68(%rdi)
	movq	%rax, 76(%rdi)
	movq	%rax, 84(%rdi)
	movq	%rax, 92(%rdi)
	movq	%rax, 100(%rdi)
	movq	%rax, 108(%rdi)
	movq	%rax, 116(%rdi)
	movq	%rax, 124(%rdi)
	movq	%rax, 132(%rdi)
.L13:
	ret
	.cfi_endproc
.LFE4:
	.size	ricemath_arch_geom__errorIP, .-ricemath_arch_geom__errorIP
	.align 2
	.globl	ricemath_arch_geom__float_types__resultD2
	.type	ricemath_arch_geom__float_types__resultD2, @function
ricemath_arch_geom__float_types__resultD2:
.LFB5:
	.cfi_startproc
	movl	%edi, %eax
	xorl	$1, %eax
	ret
	.cfi_endproc
.LFE5:
	.size	ricemath_arch_geom__float_types__resultD2, .-ricemath_arch_geom__float_types__resultD2
	.align 2
	.globl	ricemath_arch_geom__float_types__resultD3
	.type	ricemath_arch_geom__float_types__resultD3, @function
ricemath_arch_geom__float_types__resultD3:
.LFB6:
	.cfi_startproc
	movl	%edi, %eax
	ret
	.cfi_endproc
.LFE6:
	.size	ricemath_arch_geom__float_types__resultD3, .-ricemath_arch_geom__float_types__resultD3
	.align 2
	.globl	ricemath_arch_geom__float_types__resultEQ
	.type	ricemath_arch_geom__float_types__resultEQ, @function
ricemath_arch_geom__float_types__resultEQ:
.LFB7:
	.cfi_startproc
	movzbl	(%rdi), %edx
	movl	$0, %eax
	cmpb	%dl, (%rsi)
	jne	.L22
	testb	%dl, %dl
	je	.L19
	movss	4(%rdi), %xmm0
	ucomiss	4(%rsi), %xmm0
	setnp	%al
	movl	$0, %edx
	cmovne	%edx, %eax
.L22:
	ret
.L19:
	subq	$8, %rsp
	.cfi_def_cfa_offset 16
	addq	$4, %rsi
	addq	$4, %rdi
	call	ricemath_arch_geom__errorEQ
	addq	$8, %rsp
	.cfi_def_cfa_offset 8
	ret
	.cfi_endproc
.LFE7:
	.size	ricemath_arch_geom__float_types__resultEQ, .-ricemath_arch_geom__float_types__resultEQ
	.align 2
	.globl	ricemath_arch_geom__float_types__resultIP
	.type	ricemath_arch_geom__float_types__resultIP, @function
ricemath_arch_geom__float_types__resultIP:
.LFB8:
	.cfi_startproc
	movb	%sil, (%rdi)
	testb	%sil, %sil
	je	.L25
	movl	$0x00000000, 4(%rdi)
.L24:
	ret
.L25:
	movl	$0, 4(%rdi)
	movb	$2, 4(%rdi)
	jmp	.L24
	.cfi_endproc
.LFE8:
	.size	ricemath_arch_geom__float_types__resultIP, .-ricemath_arch_geom__float_types__resultIP
	.align 2
	.globl	ricemath_arch_geom__float_types__shadow_anglesIP
	.type	ricemath_arch_geom__float_types__shadow_anglesIP, @function
ricemath_arch_geom__float_types__shadow_anglesIP:
.LFB9:
	.cfi_startproc
	movl	$0x00000000, -20(%rsp)
	movl	$0x00000000, -16(%rsp)
	movb	$0, -12(%rsp)
	movq	-20(%rsp), %xmm0
	movl	-12(%rsp), %eax
	ret
	.cfi_endproc
.LFE9:
	.size	ricemath_arch_geom__float_types__shadow_anglesIP, .-ricemath_arch_geom__float_types__shadow_anglesIP
	.align 2
	.globl	ricemath_arch_geom__float_types__finite_overhangIP
	.type	ricemath_arch_geom__float_types__finite_overhangIP, @function
ricemath_arch_geom__float_types__finite_overhangIP:
.LFB10:
	.cfi_startproc
	movl	$0, %eax
	movl	$0, %edx
	movq	%rax, %rcx
	movabsq	$-4294967296, %rsi
	andq	%rsi, %rcx
	movl	%ecx, %ecx
	movq	%rcx, %rax
	movq	%rdx, %rcx
	andq	%rsi, %rcx
	movl	%ecx, %ecx
	movq	%rax, %xmm0
	movq	%rcx, %xmm1
	ret
	.cfi_endproc
.LFE10:
	.size	ricemath_arch_geom__float_types__finite_overhangIP, .-ricemath_arch_geom__float_types__finite_overhangIP
	.align 2
	.globl	ricemath_arch_geom__float_types__polygon_propsIP
	.type	ricemath_arch_geom__float_types__polygon_propsIP, @function
ricemath_arch_geom__float_types__polygon_propsIP:
.LFB11:
	.cfi_startproc
	movl	$0x00000000, (%rdi)
	movl	$0x00000000, 4(%rdi)
	movl	$0x00000000, 8(%rdi)
	movl	$0x00000000, 12(%rdi)
	movl	$0x00000000, 16(%rdi)
	ret
	.cfi_endproc
.LFE11:
	.size	ricemath_arch_geom__float_types__polygon_propsIP, .-ricemath_arch_geom__float_types__polygon_propsIP
	.align 2
	.globl	ricemath_arch_geom__float_types__arc_segmentIP
	.type	ricemath_arch_geom__float_types__arc_segmentIP, @function
ricemath_arch_geom__float_types__arc_segmentIP:
.LFB12:
	.cfi_startproc
	movl	$0, %eax
	movl	$0, %edx
	movq	%rax, %rcx
	movabsq	$-4294967296, %rsi
	andq	%rsi, %rcx
	movl	%ecx, %ecx
	movq	%rcx, %rax
	movq	%rdx, %rcx
	andq	%rsi, %rcx
	movl	%ecx, %ecx
	movq	%rax, %xmm0
	movq	%rcx, %xmm1
	ret
	.cfi_endproc
.LFE12:
	.size	ricemath_arch_geom__float_types__arc_segmentIP, .-ricemath_arch_geom__float_types__arc_segmentIP
	.align 2
	.globl	ricemath_arch_geom__float_types__stair_layoutIP
	.type	ricemath_arch_geom__float_types__stair_layoutIP, @function
ricemath_arch_geom__float_types__stair_layoutIP:
.LFB13:
	.cfi_startproc
	movl	$0, %eax
	movl	$0, %edx
	movq	%rax, %rcx
	movabsq	$-4294967296, %rsi
	andq	%rsi, %rcx
	movl	%ecx, %ecx
	movq	%rcx, %rax
	movq	%rdx, %rcx
	andq	%rsi, %rcx
	movl	%ecx, %ecx
	movq	%rcx, %rdx
	ret
	.cfi_endproc
.LFE13:
	.size	ricemath_arch_geom__float_types__stair_layoutIP, .-ricemath_arch_geom__float_types__stair_layoutIP
	.align 2
	.globl	ricemath_arch_geom__float_types__stair_limitsIP
	.type	ricemath_arch_geom__float_types__stair_limitsIP, @function
ricemath_arch_geom__float_types__stair_limitsIP:
.LFB14:
	.cfi_startproc
	movl	$0, %eax
	movl	$0, %edx
	movq	%rax, %rcx
	movabsq	$-4294967296, %rsi
	andq	%rsi, %rcx
	movl	%ecx, %ecx
	movq	%rcx, %rax
	movq	%rdx, %rcx
	andq	%rsi, %rcx
	movl	%ecx, %ecx
	movq	%rax, %xmm0
	movq	%rcx, %xmm1
	ret
	.cfi_endproc
.LFE14:
	.size	ricemath_arch_geom__float_types__stair_limitsIP, .-ricemath_arch_geom__float_types__stair_limitsIP
	.align 2
	.globl	ricemath_arch_geom__float_types__stair_checkIP
	.type	ricemath_arch_geom__float_types__stair_checkIP, @function
ricemath_arch_geom__float_types__stair_checkIP:
.LFB15:
	.cfi_startproc
	movb	$0, -11(%rsp)
	movb	$0, -10(%rsp)
	movzwl	-11(%rsp), %eax
	ret
	.cfi_endproc
.LFE15:
	.size	ricemath_arch_geom__float_types__stair_checkIP, .-ricemath_arch_geom__float_types__stair_checkIP
	.align 2
	.globl	ricemath_arch_geom__float_types__spiral_stair_layoutIP
	.type	ricemath_arch_geom__float_types__spiral_stair_layoutIP, @function
ricemath_arch_geom__float_types__spiral_stair_layoutIP:
.LFB16:
	.cfi_startproc
	movl	$0, %eax
	movl	$0, %edx
	movq	%rax, %rcx
	movabsq	$-4294967296, %rsi
	andq	%rsi, %rcx
	movl	%ecx, %ecx
	movq	%rcx, %rax
	movq	%rdx, %rcx
	andq	%rsi, %rcx
	movl	%ecx, %ecx
	movq	%rcx, %rdx
	ret
	.cfi_endproc
.LFE16:
	.size	ricemath_arch_geom__float_types__spiral_stair_layoutIP, .-ricemath_arch_geom__float_types__spiral_stair_layoutIP
	.align 2
	.globl	ricemath_arch_geom__float_types__hip_valleyIP
	.type	ricemath_arch_geom__float_types__hip_valleyIP, @function
ricemath_arch_geom__float_types__hip_valleyIP:
.LFB17:
	.cfi_startproc
	movl	$0, %eax
	movl	$0, %edx
	movq	%rax, %rcx
	movabsq	$-4294967296, %rsi
	andq	%rsi, %rcx
	movl	%ecx, %ecx
	movq	%rcx, %rax
	movq	%rdx, %rcx
	andq	%rsi, %rcx
	movl	%ecx, %ecx
	movq	%rax, %xmm0
	movq	%rcx, %xmm1
	ret
	.cfi_endproc
.LFE17:
	.size	ricemath_arch_geom__float_types__hip_valleyIP, .-ricemath_arch_geom__float_types__hip_valleyIP
	.align 2
	.globl	ricemath_arch_geom__float_types__ramp_layoutIP
	.type	ricemath_arch_geom__float_types__ramp_layoutIP, @function
ricemath_arch_geom__float_types__ramp_layoutIP:
.LFB18:
	.cfi_startproc
	movl	$0, %r8d
	movl	$0, %r9d
	movq	%r8, %rcx
	movabsq	$-4294967296, %rsi
	andq	%rsi, %rcx
	movl	%ecx, %ecx
	movq	%rcx, %r8
	movq	%r9, %rcx
	andq	%rsi, %rcx
	movl	%ecx, %ecx
	movq	%r8, %rax
	movq	%rcx, %xmm0
	ret
	.cfi_endproc
.LFE18:
	.size	ricemath_arch_geom__float_types__ramp_layoutIP, .-ricemath_arch_geom__float_types__ramp_layoutIP
	.align 2
	.globl	ricemath_arch_geom__float_types__ramp_checkIP
	.type	ricemath_arch_geom__float_types__ramp_checkIP, @function
ricemath_arch_geom__float_types__ramp_checkIP:
.LFB19:
	.cfi_startproc
	movl	$0, %eax
	movb	$0, %ah
	ret
	.cfi_endproc
.LFE19:
	.size	ricemath_arch_geom__float_types__ramp_checkIP, .-ricemath_arch_geom__float_types__ramp_checkIP
	.align 2
	.globl	ricemath_arch_geom__float_types__curved_ramp_slopesIP
	.type	ricemath_arch_geom__float_types__curved_ramp_slopesIP, @function
ricemath_arch_geom__float_types__curved_ramp_slopesIP:
.LFB20:
	.cfi_startproc
	movl	$0, %eax
	movl	$0, %edx
	movq	%rax, %rcx
	movabsq	$-4294967296, %rsi
	andq	%rsi, %rcx
	movl	%ecx, %ecx
	movq	%rcx, %rax
	movq	%rdx, %rcx
	andq	%rsi, %rcx
	movl	%ecx, %ecx
	movq	%rax, %xmm0
	movq	%rcx, %xmm1
	ret
	.cfi_endproc
.LFE20:
	.size	ricemath_arch_geom__float_types__curved_ramp_slopesIP, .-ricemath_arch_geom__float_types__curved_ramp_slopesIP
	.align 2
	.globl	ricemath_arch_geom__float_types__success
	.type	ricemath_arch_geom__float_types__success, @function
ricemath_arch_geom__float_types__success:
.LFB21:
	.cfi_startproc
	movq	%rdi, %rax
	movd	%xmm0, %edx
	salq	$32, %rdx
	orq	$1, %rdx
	movq	%rdx, (%rdi)
	ret
	.cfi_endproc
.LFE21:
	.size	ricemath_arch_geom__float_types__success, .-ricemath_arch_geom__float_types__success
	.align 2
	.globl	ricemath_arch_geom__float_types__failed
	.type	ricemath_arch_geom__float_types__failed, @function
ricemath_arch_geom__float_types__failed:
.LFB22:
	.cfi_startproc
	subq	$32, %rsp
	.cfi_def_cfa_offset 40
	movq	%rdi, %rax
	movq	%rsi, %rcx
	movb	$0, -120(%rsp)
	movzbl	(%rsi), %edx
	andl	$-3, %edx
	negb	%dl
	sbbq	%rdx, %rdx
	andl	$136, %edx
	leaq	-116(%rsp), %rdi
	addq	$4, %rdx
	cmpl	$64, %edx
	jnb	.L42
	testb	$32, %dl
	jne	.L54
	testb	$16, %dl
	jne	.L55
	testb	$8, %dl
	jne	.L56
	testb	$4, %dl
	jne	.L57
	testl	%edx, %edx
	je	.L43
	movzbl	(%rsi), %edx
	movb	%dl, -116(%rsp)
.L43:
	movdqa	-120(%rsp), %xmm4
	movups	%xmm4, (%rax)
	movdqa	-104(%rsp), %xmm5
	movups	%xmm5, 16(%rax)
	movdqa	-88(%rsp), %xmm6
	movups	%xmm6, 32(%rax)
	movdqa	-72(%rsp), %xmm7
	movups	%xmm7, 48(%rax)
	movdqa	-56(%rsp), %xmm1
	movups	%xmm1, 64(%rax)
	movdqa	-40(%rsp), %xmm2
	movups	%xmm2, 80(%rax)
	movdqa	-24(%rsp), %xmm3
	movups	%xmm3, 96(%rax)
	movdqa	-8(%rsp), %xmm4
	movups	%xmm4, 112(%rax)
	movdqa	8(%rsp), %xmm5
	movups	%xmm5, 128(%rax)
	addq	$32, %rsp
	.cfi_remember_state
	.cfi_def_cfa_offset 8
	ret
.L54:
	.cfi_restore_state
	movdqu	(%rsi), %xmm0
	movups	%xmm0, -116(%rsp)
	movdqu	16(%rsi), %xmm0
	movups	%xmm0, -100(%rsp)
	leaq	32(%rdi,%rdx), %rsi
	leaq	32(%rcx,%rdx), %rdx
	movdqu	-64(%rdx), %xmm0
	movups	%xmm0, -64(%rsi)
	movdqu	-48(%rdx), %xmm0
	movups	%xmm0, -48(%rsi)
	jmp	.L43
.L55:
	movdqu	(%rsi), %xmm0
	movups	%xmm0, -116(%rsp)
	movdqu	-16(%rsi,%rdx), %xmm0
	movups	%xmm0, -16(%rdi,%rdx)
	jmp	.L43
.L56:
	movq	(%rsi), %rsi
	movq	%rsi, -116(%rsp)
	movq	-8(%rcx,%rdx), %rcx
	movq	%rcx, -8(%rdi,%rdx)
	jmp	.L43
.L57:
	movl	(%rsi), %esi
	movl	%esi, -116(%rsp)
	movl	-4(%rcx,%rdx), %ecx
	movl	%ecx, -4(%rdi,%rdx)
	jmp	.L43
.L42:
	leaq	(%rdi,%rdx), %rsi
	leaq	(%rcx,%rdx), %r8
	movdqu	-64(%r8), %xmm0
	movups	%xmm0, -64(%rsi)
	movdqu	-48(%r8), %xmm0
	movups	%xmm0, -48(%rsi)
	movdqu	-32(%r8), %xmm0
	movups	%xmm0, -32(%rsi)
	movdqu	-16(%r8), %xmm0
	movups	%xmm0, -16(%rsi)
	subl	$1, %edx
	cmpl	$64, %edx
	jb	.L43
	andl	$-64, %edx
	movl	$0, %r8d
.L49:
	movl	%r8d, %esi
	movdqu	(%rcx,%rsi), %xmm3
	movdqu	16(%rcx,%rsi), %xmm2
	movdqu	32(%rcx,%rsi), %xmm1
	movdqu	48(%rcx,%rsi), %xmm0
	movups	%xmm3, (%rdi,%rsi)
	movups	%xmm2, 16(%rdi,%rsi)
	movups	%xmm1, 32(%rdi,%rsi)
	movups	%xmm0, 48(%rdi,%rsi)
	addl	$64, %r8d
	cmpl	%edx, %r8d
	jb	.L49
	jmp	.L43
	.cfi_endproc
.LFE22:
	.size	ricemath_arch_geom__float_types__failed, .-ricemath_arch_geom__float_types__failed
	.align 2
	.globl	ricemath_arch_geom__long_float_types__resultD2
	.type	ricemath_arch_geom__long_float_types__resultD2, @function
ricemath_arch_geom__long_float_types__resultD2:
.LFB23:
	.cfi_startproc
	movl	%edi, %eax
	xorl	$1, %eax
	ret
	.cfi_endproc
.LFE23:
	.size	ricemath_arch_geom__long_float_types__resultD2, .-ricemath_arch_geom__long_float_types__resultD2
	.align 2
	.globl	ricemath_arch_geom__long_float_types__resultD3
	.type	ricemath_arch_geom__long_float_types__resultD3, @function
ricemath_arch_geom__long_float_types__resultD3:
.LFB24:
	.cfi_startproc
	movl	%edi, %eax
	ret
	.cfi_endproc
.LFE24:
	.size	ricemath_arch_geom__long_float_types__resultD3, .-ricemath_arch_geom__long_float_types__resultD3
	.align 2
	.globl	ricemath_arch_geom__long_float_types__resultEQ
	.type	ricemath_arch_geom__long_float_types__resultEQ, @function
ricemath_arch_geom__long_float_types__resultEQ:
.LFB25:
	.cfi_startproc
	movzbl	(%rdi), %edx
	movl	$0, %eax
	cmpb	%dl, (%rsi)
	jne	.L65
	testb	%dl, %dl
	je	.L62
	movsd	8(%rdi), %xmm0
	ucomisd	8(%rsi), %xmm0
	setnp	%al
	movl	$0, %edx
	cmovne	%edx, %eax
.L65:
	ret
.L62:
	subq	$8, %rsp
	.cfi_def_cfa_offset 16
	addq	$8, %rsi
	addq	$8, %rdi
	call	ricemath_arch_geom__errorEQ
	addq	$8, %rsp
	.cfi_def_cfa_offset 8
	ret
	.cfi_endproc
.LFE25:
	.size	ricemath_arch_geom__long_float_types__resultEQ, .-ricemath_arch_geom__long_float_types__resultEQ
	.align 2
	.globl	ricemath_arch_geom__long_float_types__resultIP
	.type	ricemath_arch_geom__long_float_types__resultIP, @function
ricemath_arch_geom__long_float_types__resultIP:
.LFB26:
	.cfi_startproc
	movb	%sil, (%rdi)
	testb	%sil, %sil
	je	.L68
	movq	$0x000000000, 8(%rdi)
.L67:
	ret
.L68:
	movl	$0, 8(%rdi)
	movb	$2, 8(%rdi)
	jmp	.L67
	.cfi_endproc
.LFE26:
	.size	ricemath_arch_geom__long_float_types__resultIP, .-ricemath_arch_geom__long_float_types__resultIP
	.align 2
	.globl	ricemath_arch_geom__long_float_types__shadow_anglesIP
	.type	ricemath_arch_geom__long_float_types__shadow_anglesIP, @function
ricemath_arch_geom__long_float_types__shadow_anglesIP:
.LFB27:
	.cfi_startproc
	movq	$0x000000000, (%rdi)
	movq	$0x000000000, 8(%rdi)
	movb	$0, 16(%rdi)
	ret
	.cfi_endproc
.LFE27:
	.size	ricemath_arch_geom__long_float_types__shadow_anglesIP, .-ricemath_arch_geom__long_float_types__shadow_anglesIP
	.align 2
	.globl	ricemath_arch_geom__long_float_types__finite_overhangIP
	.type	ricemath_arch_geom__long_float_types__finite_overhangIP, @function
ricemath_arch_geom__long_float_types__finite_overhangIP:
.LFB28:
	.cfi_startproc
	movq	$0x000000000, (%rdi)
	movq	$0x000000000, 8(%rdi)
	movq	$0x000000000, 16(%rdi)
	movq	$0x000000000, 24(%rdi)
	ret
	.cfi_endproc
.LFE28:
	.size	ricemath_arch_geom__long_float_types__finite_overhangIP, .-ricemath_arch_geom__long_float_types__finite_overhangIP
	.align 2
	.globl	ricemath_arch_geom__long_float_types__polygon_propsIP
	.type	ricemath_arch_geom__long_float_types__polygon_propsIP, @function
ricemath_arch_geom__long_float_types__polygon_propsIP:
.LFB29:
	.cfi_startproc
	movq	$0x000000000, (%rdi)
	movq	$0x000000000, 8(%rdi)
	movq	$0x000000000, 16(%rdi)
	movq	$0x000000000, 24(%rdi)
	movq	$0x000000000, 32(%rdi)
	ret
	.cfi_endproc
.LFE29:
	.size	ricemath_arch_geom__long_float_types__polygon_propsIP, .-ricemath_arch_geom__long_float_types__polygon_propsIP
	.align 2
	.globl	ricemath_arch_geom__long_float_types__arc_segmentIP
	.type	ricemath_arch_geom__long_float_types__arc_segmentIP, @function
ricemath_arch_geom__long_float_types__arc_segmentIP:
.LFB30:
	.cfi_startproc
	movq	$0x000000000, (%rdi)
	movq	$0x000000000, 8(%rdi)
	movq	$0x000000000, 16(%rdi)
	movq	$0x000000000, 24(%rdi)
	ret
	.cfi_endproc
.LFE30:
	.size	ricemath_arch_geom__long_float_types__arc_segmentIP, .-ricemath_arch_geom__long_float_types__arc_segmentIP
	.align 2
	.globl	ricemath_arch_geom__long_float_types__stair_layoutIP
	.type	ricemath_arch_geom__long_float_types__stair_layoutIP, @function
ricemath_arch_geom__long_float_types__stair_layoutIP:
.LFB31:
	.cfi_startproc
	movl	$0, (%rdi)
	movq	$0x000000000, 8(%rdi)
	movl	$0, 16(%rdi)
	movq	$0x000000000, 24(%rdi)
	ret
	.cfi_endproc
.LFE31:
	.size	ricemath_arch_geom__long_float_types__stair_layoutIP, .-ricemath_arch_geom__long_float_types__stair_layoutIP
	.align 2
	.globl	ricemath_arch_geom__long_float_types__stair_limitsIP
	.type	ricemath_arch_geom__long_float_types__stair_limitsIP, @function
ricemath_arch_geom__long_float_types__stair_limitsIP:
.LFB32:
	.cfi_startproc
	movq	$0x000000000, (%rdi)
	movq	$0x000000000, 8(%rdi)
	movq	$0x000000000, 16(%rdi)
	movq	$0x000000000, 24(%rdi)
	ret
	.cfi_endproc
.LFE32:
	.size	ricemath_arch_geom__long_float_types__stair_limitsIP, .-ricemath_arch_geom__long_float_types__stair_limitsIP
	.align 2
	.globl	ricemath_arch_geom__long_float_types__stair_checkIP
	.type	ricemath_arch_geom__long_float_types__stair_checkIP, @function
ricemath_arch_geom__long_float_types__stair_checkIP:
.LFB33:
	.cfi_startproc
	movb	$0, -11(%rsp)
	movb	$0, -10(%rsp)
	movzwl	-11(%rsp), %eax
	ret
	.cfi_endproc
.LFE33:
	.size	ricemath_arch_geom__long_float_types__stair_checkIP, .-ricemath_arch_geom__long_float_types__stair_checkIP
	.align 2
	.globl	ricemath_arch_geom__long_float_types__spiral_stair_layoutIP
	.type	ricemath_arch_geom__long_float_types__spiral_stair_layoutIP, @function
ricemath_arch_geom__long_float_types__spiral_stair_layoutIP:
.LFB34:
	.cfi_startproc
	movl	$0, (%rdi)
	movq	$0x000000000, 8(%rdi)
	movl	$0, 16(%rdi)
	movq	$0x000000000, 24(%rdi)
	ret
	.cfi_endproc
.LFE34:
	.size	ricemath_arch_geom__long_float_types__spiral_stair_layoutIP, .-ricemath_arch_geom__long_float_types__spiral_stair_layoutIP
	.align 2
	.globl	ricemath_arch_geom__long_float_types__hip_valleyIP
	.type	ricemath_arch_geom__long_float_types__hip_valleyIP, @function
ricemath_arch_geom__long_float_types__hip_valleyIP:
.LFB35:
	.cfi_startproc
	movq	$0x000000000, (%rdi)
	movq	$0x000000000, 8(%rdi)
	movq	$0x000000000, 16(%rdi)
	movq	$0x000000000, 24(%rdi)
	ret
	.cfi_endproc
.LFE35:
	.size	ricemath_arch_geom__long_float_types__hip_valleyIP, .-ricemath_arch_geom__long_float_types__hip_valleyIP
	.align 2
	.globl	ricemath_arch_geom__long_float_types__ramp_layoutIP
	.type	ricemath_arch_geom__long_float_types__ramp_layoutIP, @function
ricemath_arch_geom__long_float_types__ramp_layoutIP:
.LFB36:
	.cfi_startproc
	movl	$0, (%rdi)
	movq	$0x000000000, 8(%rdi)
	movq	$0x000000000, 16(%rdi)
	movq	$0x000000000, 24(%rdi)
	ret
	.cfi_endproc
.LFE36:
	.size	ricemath_arch_geom__long_float_types__ramp_layoutIP, .-ricemath_arch_geom__long_float_types__ramp_layoutIP
	.align 2
	.globl	ricemath_arch_geom__long_float_types__ramp_checkIP
	.type	ricemath_arch_geom__long_float_types__ramp_checkIP, @function
ricemath_arch_geom__long_float_types__ramp_checkIP:
.LFB37:
	.cfi_startproc
	movl	$0, %eax
	movb	$0, %ah
	ret
	.cfi_endproc
.LFE37:
	.size	ricemath_arch_geom__long_float_types__ramp_checkIP, .-ricemath_arch_geom__long_float_types__ramp_checkIP
	.align 2
	.globl	ricemath_arch_geom__long_float_types__curved_ramp_slopesIP
	.type	ricemath_arch_geom__long_float_types__curved_ramp_slopesIP, @function
ricemath_arch_geom__long_float_types__curved_ramp_slopesIP:
.LFB38:
	.cfi_startproc
	movq	$0x000000000, (%rdi)
	movq	$0x000000000, 8(%rdi)
	movq	$0x000000000, 16(%rdi)
	movq	$0x000000000, 24(%rdi)
	ret
	.cfi_endproc
.LFE38:
	.size	ricemath_arch_geom__long_float_types__curved_ramp_slopesIP, .-ricemath_arch_geom__long_float_types__curved_ramp_slopesIP
	.align 2
	.globl	ricemath_arch_geom__long_float_types__success
	.type	ricemath_arch_geom__long_float_types__success, @function
ricemath_arch_geom__long_float_types__success:
.LFB39:
	.cfi_startproc
	movq	%rdi, %rax
	movq	$1, (%rdi)
	movq	%xmm0, 8(%rdi)
	ret
	.cfi_endproc
.LFE39:
	.size	ricemath_arch_geom__long_float_types__success, .-ricemath_arch_geom__long_float_types__success
	.align 2
	.globl	ricemath_arch_geom__long_float_types__failed
	.type	ricemath_arch_geom__long_float_types__failed, @function
ricemath_arch_geom__long_float_types__failed:
.LFB40:
	.cfi_startproc
	subq	$48, %rsp
	.cfi_def_cfa_offset 56
	movq	%rdi, %rax
	movq	%rsi, %rcx
	movb	$0, -120(%rsp)
	movzbl	(%rsi), %edx
	andl	$-3, %edx
	negb	%dl
	sbbq	%rdx, %rdx
	andl	$136, %edx
	leaq	-112(%rsp), %rdi
	addq	$4, %rdx
	cmpl	$64, %edx
	jnb	.L85
	testb	$32, %dl
	jne	.L97
	testb	$16, %dl
	jne	.L98
	testb	$8, %dl
	jne	.L99
	testb	$4, %dl
	jne	.L100
	testl	%edx, %edx
	je	.L86
	movzbl	(%rsi), %edx
	movb	%dl, -112(%rsp)
.L86:
	movdqa	-120(%rsp), %xmm4
	movups	%xmm4, (%rax)
	movdqa	-104(%rsp), %xmm5
	movups	%xmm5, 16(%rax)
	movdqa	-88(%rsp), %xmm6
	movups	%xmm6, 32(%rax)
	movdqa	-72(%rsp), %xmm7
	movups	%xmm7, 48(%rax)
	movdqa	-56(%rsp), %xmm1
	movups	%xmm1, 64(%rax)
	movdqa	-40(%rsp), %xmm2
	movups	%xmm2, 80(%rax)
	movdqa	-24(%rsp), %xmm3
	movups	%xmm3, 96(%rax)
	movdqa	-8(%rsp), %xmm4
	movups	%xmm4, 112(%rax)
	movdqa	8(%rsp), %xmm5
	movups	%xmm5, 128(%rax)
	movq	24(%rsp), %rdx
	movq	%rdx, 144(%rax)
	addq	$48, %rsp
	.cfi_remember_state
	.cfi_def_cfa_offset 8
	ret
.L97:
	.cfi_restore_state
	movdqu	(%rsi), %xmm0
	movups	%xmm0, -112(%rsp)
	movdqu	16(%rsi), %xmm0
	movups	%xmm0, -96(%rsp)
	leaq	32(%rdi,%rdx), %rsi
	leaq	32(%rcx,%rdx), %rdx
	movdqu	-64(%rdx), %xmm0
	movups	%xmm0, -64(%rsi)
	movdqu	-48(%rdx), %xmm0
	movups	%xmm0, -48(%rsi)
	jmp	.L86
.L98:
	movdqu	(%rsi), %xmm0
	movups	%xmm0, -112(%rsp)
	movdqu	-16(%rsi,%rdx), %xmm0
	movups	%xmm0, -16(%rdi,%rdx)
	jmp	.L86
.L99:
	movq	(%rsi), %rsi
	movq	%rsi, -112(%rsp)
	movq	-8(%rcx,%rdx), %rcx
	movq	%rcx, -8(%rdi,%rdx)
	jmp	.L86
.L100:
	movl	(%rsi), %esi
	movl	%esi, -112(%rsp)
	movl	-4(%rcx,%rdx), %ecx
	movl	%ecx, -4(%rdi,%rdx)
	jmp	.L86
.L85:
	leaq	(%rdi,%rdx), %rsi
	leaq	(%rcx,%rdx), %r8
	movdqu	-64(%r8), %xmm0
	movups	%xmm0, -64(%rsi)
	movdqu	-48(%r8), %xmm0
	movups	%xmm0, -48(%rsi)
	movdqu	-32(%r8), %xmm0
	movups	%xmm0, -32(%rsi)
	movdqu	-16(%r8), %xmm0
	movups	%xmm0, -16(%rsi)
	subl	$1, %edx
	cmpl	$64, %edx
	jb	.L86
	andl	$-64, %edx
	movl	$0, %r8d
.L92:
	movl	%r8d, %esi
	movdqu	(%rcx,%rsi), %xmm3
	movdqu	16(%rcx,%rsi), %xmm2
	movdqu	32(%rcx,%rsi), %xmm1
	movdqu	48(%rcx,%rsi), %xmm0
	movups	%xmm3, (%rdi,%rsi)
	movups	%xmm2, 16(%rdi,%rsi)
	movups	%xmm1, 32(%rdi,%rsi)
	movups	%xmm0, 48(%rdi,%rsi)
	addl	$64, %r8d
	cmpl	%edx, %r8d
	jb	.L92
	jmp	.L86
	.cfi_endproc
.LFE40:
	.size	ricemath_arch_geom__long_float_types__failed, .-ricemath_arch_geom__long_float_types__failed
	.align 2
	.globl	ricemath_arch_geom__batch_errorIP
	.type	ricemath_arch_geom__batch_errorIP, @function
ricemath_arch_geom__batch_errorIP:
.LFB41:
	.cfi_startproc
	movl	$0, (%rdi)
	movabsq	$2314885530818453536, %rax
	movq	%rax, 4(%rdi)
	movq	%rax, 12(%rdi)
	movq	%rax, 20(%rdi)
	movq	%rax, 28(%rdi)
	movq	%rax, 36(%rdi)
	movq	%rax, 44(%rdi)
	movq	%rax, 52(%rdi)
	movq	%rax, 60(%rdi)
	movl	$0, 68(%rdi)
	movl	$0, 72(%rdi)
	ret
	.cfi_endproc
.LFE41:
	.size	ricemath_arch_geom__batch_errorIP, .-ricemath_arch_geom__batch_errorIP
	.section	.rodata.str1.8,"aMS",@progbits,1
	.align 8
.LC4:
	.string	"failed precondition from ricemath_arch_geom.ads:32"
	.section	.rodata
.LC5:
	.ascii	"ricemath_arch_geom.adb"
	.zero	1
	.align 8
.LC0:
	.long	1
	.long	50
	.text
	.align 2
	.globl	ricemath_arch_geom__invalid
	.type	ricemath_arch_geom__invalid, @function
ricemath_arch_geom__invalid:
.LFB42:
	.cfi_startproc
	pushq	%r15
	.cfi_def_cfa_offset 16
	.cfi_offset 15, -16
	pushq	%r14
	.cfi_def_cfa_offset 24
	.cfi_offset 14, -24
	pushq	%r13
	.cfi_def_cfa_offset 32
	.cfi_offset 13, -32
	pushq	%r12
	.cfi_def_cfa_offset 40
	.cfi_offset 12, -40
	pushq	%rbp
	.cfi_def_cfa_offset 48
	.cfi_offset 6, -48
	pushq	%rbx
	.cfi_def_cfa_offset 56
	.cfi_offset 3, -56
	subq	$152, %rsp
	.cfi_def_cfa_offset 208
	movq	%rdi, %rbx
	movq	%rcx, %r15
	movl	4(%rdx), %eax
	movl	(%rdx), %ecx
	movslq	%ecx, %r9
	movslq	%eax, %rdi
	leaq	63(%r9), %rdx
	cmpq	%rdi, %rdx
	jl	.L119
	movl	4(%r8), %ebp
	movl	(%r8), %r12d
	movslq	%r12d, %r14
	movslq	%ebp, %r13
	leaq	63(%r14), %rdx
	cmpq	%r13, %rdx
	jl	.L120
	movabsq	$2314885530818453536, %r10
	movq	%r10, 12(%rsp)
	movq	%r10, 20(%rsp)
	movq	%r10, 28(%rsp)
	movq	%r10, 36(%rsp)
	movq	%r10, 44(%rsp)
	movq	%r10, 52(%rsp)
	movq	%r10, 60(%rsp)
	movq	%r10, 68(%rsp)
	movq	%r10, 76(%rsp)
	movq	%r10, 84(%rsp)
	movq	%r10, 92(%rsp)
	movq	%r10, 100(%rsp)
	movq	%r10, 108(%rsp)
	movq	%r10, 116(%rsp)
	movq	%r10, 124(%rsp)
	movq	%r10, 132(%rsp)
	cmpl	%ecx, %eax
	jl	.L105
	leal	1(%rax), %r10d
	subl	%ecx, %r10d
	cmpl	$64, %r10d
	jg	.L121
	movl	$0, %r8d
	cmpl	%r12d, %ebp
	jge	.L112
.L113:
	leal	1(%rax), %edx
	subl	%ecx, %edx
	movl	$0, %eax
	cmovs	%eax, %edx
	movslq	%edx, %rax
	subq	%r9, %rdi
	addq	$1, %rdi
	cmpq	%rdi, %rax
	jne	.L109
	movq	%rax, %rdx
	jmp	.L108
.L119:
	leaq	.LC4(%rip), %rdi
	leaq	.LC0(%rip), %rsi
	call	system__assertions__raise_assert_failure@PLT
.L120:
	leaq	.LC4(%rip), %rdi
	leaq	.LC0(%rip), %rsi
	call	system__assertions__raise_assert_failure@PLT
.L121:
	movl	$9, %esi
	leaq	.LC5(%rip), %rdi
	call	__gnat_rcheck_CE_Range_Check@PLT
.L105:
	cmpl	%r12d, %ebp
	jl	.L114
	movl	$0, %r10d
.L112:
	leal	1(%rbp), %r8d
	subl	%r12d, %r8d
	cmpl	$64, %r8d
	jg	.L122
.L107:
	movl	$0, %edx
	cmpl	%ecx, %eax
	jge	.L113
.L108:
	movl	%r10d, 4(%rsp)
	movl	%r8d, 8(%rsp)
	leaq	12(%rsp), %rdi
	call	memcpy@PLT
	cmpl	%r12d, %ebp
	jl	.L116
	addl	$1, %ebp
	subl	%r12d, %ebp
	movl	$0, %eax
	cmovs	%eax, %ebp
	movslq	%ebp, %rax
	subq	%r14, %r13
	addq	$1, %r13
	cmpq	%r13, %rax
	jne	.L111
	movq	%rax, %rdx
	jmp	.L110
.L122:
	movl	$10, %esi
	leaq	.LC5(%rip), %rdi
	call	__gnat_rcheck_CE_Range_Check@PLT
.L114:
	movl	$0, %r10d
	movl	$0, %r8d
	jmp	.L107
.L109:
	movl	$11, %esi
	leaq	.LC5(%rip), %rdi
	call	__gnat_rcheck_CE_Length_Check@PLT
.L111:
	movl	$12, %esi
	leaq	.LC5(%rip), %rdi
	call	__gnat_rcheck_CE_Length_Check@PLT
.L116:
	movl	$0, %edx
.L110:
	leaq	76(%rsp), %rdi
	movq	%r15, %rsi
	call	memcpy@PLT
	movb	$1, (%rsp)
	movdqa	(%rsp), %xmm0
	movups	%xmm0, (%rbx)
	movdqa	16(%rsp), %xmm1
	movups	%xmm1, 16(%rbx)
	movdqa	32(%rsp), %xmm2
	movups	%xmm2, 32(%rbx)
	movdqa	48(%rsp), %xmm3
	movups	%xmm3, 48(%rbx)
	movdqa	64(%rsp), %xmm4
	movups	%xmm4, 64(%rbx)
	movdqa	80(%rsp), %xmm5
	movups	%xmm5, 80(%rbx)
	movdqa	96(%rsp), %xmm6
	movups	%xmm6, 96(%rbx)
	movdqa	112(%rsp), %xmm7
	movups	%xmm7, 112(%rbx)
	movdqu	124(%rsp), %xmm0
	movups	%xmm0, 124(%rbx)
	movq	%rbx, %rax
	addq	$152, %rsp
	.cfi_def_cfa_offset 56
	popq	%rbx
	.cfi_def_cfa_offset 48
	popq	%rbp
	.cfi_def_cfa_offset 40
	popq	%r12
	.cfi_def_cfa_offset 32
	popq	%r13
	.cfi_def_cfa_offset 24
	popq	%r14
	.cfi_def_cfa_offset 16
	popq	%r15
	.cfi_def_cfa_offset 8
	ret
	.cfi_endproc
.LFE42:
	.size	ricemath_arch_geom__invalid, .-ricemath_arch_geom__invalid
	.align 2
	.globl	ricemath_arch_geom__message
	.type	ricemath_arch_geom__message, @function
ricemath_arch_geom__message:
.LFB43:
	.cfi_startproc
	pushq	%r14
	.cfi_def_cfa_offset 16
	.cfi_offset 14, -16
	pushq	%rbx
	.cfi_def_cfa_offset 24
	.cfi_offset 3, -24
	subq	$152, %rsp
	.cfi_def_cfa_offset 176
	movzbl	(%rdi), %edx
	cmpb	$2, %dl
	ja	.L165
	movq	%rdi, %rax
	testb	%dl, %dl
	je	.L125
	cmpb	$2, %dl
	je	.L126
	movl	4(%rdi), %ecx
	cmpl	$64, %ecx
	ja	.L166
	movl	8(%rdi), %ebx
	cmpl	$64, %ebx
	ja	.L167
	testl	%ecx, %ecx
	movl	$0, %edx
	cmovs	%edx, %ecx
	leal	16(%rcx), %esi
	testl	%ebx, %ebx
	cmovs	%edx, %ebx
	addl	%esi, %ebx
	movabsq	$2334106421097295465, %rdi
	movq	%rdi, (%rsp)
	movabsq	$2338623232261300324, %rdi
	movq	%rdi, 6(%rsp)
	leaq	14(%rsp), %rdi
	leal	14(%rcx), %edx
	movl	$14, %r8d
	cmpl	%r8d, %edx
	cmovl	%r8d, %edx
	movslq	%edx, %rdx
	subq	$14, %rdx
	leaq	12(%rax), %r9
	cmpl	$64, %edx
	jnb	.L131
	testb	$32, %dl
	jne	.L168
	testb	$16, %dl
	jne	.L169
	testb	$8, %dl
	jne	.L170
	testb	$4, %dl
	jne	.L171
	testl	%edx, %edx
	je	.L132
	movzbl	12(%rax), %r8d
	movb	%r8b, 14(%rsp)
	testb	$2, %dl
	jne	.L172
.L132:
	leal	15(%rcx), %edx
	movslq	%edx, %rdx
	movw	$8250, -1(%rsp,%rdx)
	movl	$0, %r8d
	leal	1(%rbx), %edx
	movslq	%edx, %rdx
	leal	17(%rcx), %edi
	movslq	%edi, %rdi
	subq	%rdi, %rdx
	cmpl	%ebx, %esi
	cmovl	%rdx, %r8
	addl	$16, %ecx
	movslq	%ecx, %rcx
	leaq	(%rsp,%rcx), %rdx
	leaq	76(%rax), %rcx
	cmpq	$64, %r8
	jnb	.L141
	testb	$32, %r8b
	jne	.L173
	testb	$16, %r8b
	jne	.L174
	testb	$8, %r8b
	jne	.L175
	testb	$4, %r8b
	jne	.L176
	testq	%r8, %r8
	je	.L142
	movzbl	76(%rax), %eax
	movb	%al, (%rdx)
	testb	$2, %r8b
	jne	.L177
.L142:
	testl	%ebx, %ebx
	movl	$0, %eax
	cmovns	%ebx, %eax
	movl	%eax, %r14d
	movslq	%eax, %rdi
	addq	$11, %rdi
	andq	$-4, %rdi
	movl	$4, %esi
	call	system__secondary_stack__ss_allocate@PLT
	movl	$1, (%rax)
	movl	%ebx, 4(%rax)
	leaq	8(%rax), %rcx
	movq	%rsp, %rdi
	cmpl	$64, %r14d
	jnb	.L150
	testb	$32, %r14b
	jne	.L178
	testb	$16, %r14b
	jne	.L179
	testb	$8, %r14b
	jne	.L180
	testb	$4, %r14b
	jne	.L181
	testl	%r14d, %r14d
	je	.L151
	movzbl	(%rsp), %edx
	movb	%dl, 8(%rax)
	testb	$2, %r14b
	jne	.L182
.L151:
	movq	%rax, %rdx
	movq	%rcx, %rax
	jmp	.L128
.L165:
	movl	$18, %esi
	leaq	.LC5(%rip), %rdi
	call	__gnat_rcheck_CE_Invalid_Data@PLT
.L125:
	movl	$4, %esi
	movl	$8, %edi
	call	system__secondary_stack__ss_allocate@PLT
	movl	$1, (%rax)
	movl	$0, 4(%rax)
	leaq	8(%rax), %rdx
	xchgq	%rdx, %rax
.L128:
	addq	$152, %rsp
	.cfi_remember_state
	.cfi_def_cfa_offset 24
	popq	%rbx
	.cfi_def_cfa_offset 16
	popq	%r14
	.cfi_def_cfa_offset 8
	ret
.L126:
	.cfi_restore_state
	movl	$4, %esi
	movl	$44, %edi
	call	system__secondary_stack__ss_allocate@PLT
	movl	$1, (%rax)
	movl	$36, 4(%rax)
	movabsq	$8463219665603487860, %rbx
	movabsq	$8029390865705235564, %rsi
	movq	%rbx, 8(%rax)
	movq	%rsi, 16(%rax)
	movabsq	$7310584018064777332, %rbx
	movabsq	$2334386829831072032, %rsi
	movq	%rbx, 24(%rax)
	movq	%rsi, 32(%rax)
	movl	$1701869940, 40(%rax)
	leaq	8(%rax), %rdx
	xchgq	%rdx, %rax
	jmp	.L128
.L166:
	movl	$28, %esi
	leaq	.LC5(%rip), %rdi
	call	__gnat_rcheck_CE_Invalid_Data@PLT
.L167:
	movl	$30, %esi
	leaq	.LC5(%rip), %rdi
	call	__gnat_rcheck_CE_Invalid_Data@PLT
.L168:
	movdqu	12(%rax), %xmm0
	movups	%xmm0, 14(%rsp)
	movdqu	16(%r9), %xmm0
	movups	%xmm0, 30(%rsp)
	movl	%edx, %edx
	leaq	32(%rdi,%rdx), %rdi
	leaq	32(%r9,%rdx), %rdx
	movdqu	-64(%rdx), %xmm0
	movups	%xmm0, -64(%rdi)
	movdqu	-48(%rdx), %xmm0
	movups	%xmm0, -48(%rdi)
	jmp	.L132
.L169:
	movdqu	12(%rax), %xmm0
	movups	%xmm0, 14(%rsp)
	movl	%edx, %edx
	movdqu	-16(%r9,%rdx), %xmm0
	movups	%xmm0, -16(%rdi,%rdx)
	jmp	.L132
.L170:
	movq	12(%rax), %r8
	movq	%r8, 14(%rsp)
	movl	%edx, %edx
	movq	-8(%r9,%rdx), %r8
	movq	%r8, -8(%rdi,%rdx)
	jmp	.L132
.L171:
	movl	12(%rax), %r8d
	movl	%r8d, 14(%rsp)
	movl	%edx, %edx
	movl	-4(%r9,%rdx), %r8d
	movl	%r8d, -4(%rdi,%rdx)
	jmp	.L132
.L172:
	movl	%edx, %edx
	movzwl	-2(%r9,%rdx), %r8d
	movw	%r8w, -2(%rdi,%rdx)
	jmp	.L132
.L131:
	movl	%edx, %r8d
	leaq	(%rdi,%r8), %r10
	addq	%r9, %r8
	movdqu	-64(%r8), %xmm0
	movups	%xmm0, -64(%r10)
	movdqu	-48(%r8), %xmm0
	movups	%xmm0, -48(%r10)
	movdqu	-32(%r8), %xmm0
	movups	%xmm0, -32(%r10)
	movdqu	-16(%r8), %xmm0
	movups	%xmm0, -16(%r10)
	subl	$1, %edx
	cmpl	$64, %edx
	jb	.L132
	andl	$-64, %edx
	movl	$0, %r10d
.L138:
	movl	%r10d, %r8d
	movdqu	(%r9,%r8), %xmm3
	movdqu	16(%r9,%r8), %xmm2
	movdqu	32(%r9,%r8), %xmm1
	movdqu	48(%r9,%r8), %xmm0
	movups	%xmm3, (%rdi,%r8)
	movups	%xmm2, 16(%rdi,%r8)
	movups	%xmm1, 32(%rdi,%r8)
	movups	%xmm0, 48(%rdi,%r8)
	addl	$64, %r10d
	cmpl	%edx, %r10d
	jb	.L138
	jmp	.L132
.L173:
	movdqu	76(%rax), %xmm0
	movups	%xmm0, (%rdx)
	movdqu	16(%rcx), %xmm0
	movups	%xmm0, 16(%rdx)
	movdqu	-32(%rcx,%r8), %xmm0
	movups	%xmm0, -32(%rdx,%r8)
	movdqu	-16(%rcx,%r8), %xmm0
	movups	%xmm0, -16(%rdx,%r8)
	jmp	.L142
.L174:
	movdqu	76(%rax), %xmm0
	movups	%xmm0, (%rdx)
	movdqu	-16(%rcx,%r8), %xmm0
	movups	%xmm0, -16(%rdx,%r8)
	jmp	.L142
.L175:
	movq	76(%rax), %rax
	movq	%rax, (%rdx)
	movq	-8(%rcx,%r8), %rax
	movq	%rax, -8(%rdx,%r8)
	jmp	.L142
.L176:
	movl	76(%rax), %eax
	movl	%eax, (%rdx)
	movl	-4(%rcx,%r8), %eax
	movl	%eax, -4(%rdx,%r8)
	jmp	.L142
.L177:
	movzwl	-2(%rcx,%r8), %eax
	movw	%ax, -2(%r8,%rdx)
	jmp	.L142
.L141:
	movdqu	-64(%rcx,%r8), %xmm0
	movups	%xmm0, -64(%r8,%rdx)
	movdqu	-48(%rcx,%r8), %xmm0
	movups	%xmm0, -48(%r8,%rdx)
	movdqu	-32(%rcx,%r8), %xmm0
	movups	%xmm0, -32(%r8,%rdx)
	movdqu	-16(%rcx,%r8), %xmm0
	movups	%xmm0, -16(%r8,%rdx)
	leaq	-1(%r8), %rsi
	cmpq	$64, %rsi
	jb	.L142
	andq	$-64, %rsi
	movl	$0, %eax
.L148:
	movdqu	(%rcx,%rax), %xmm3
	movdqu	16(%rcx,%rax), %xmm2
	movdqu	32(%rcx,%rax), %xmm1
	movdqu	48(%rcx,%rax), %xmm0
	movups	%xmm3, (%rdx,%rax)
	movups	%xmm2, 16(%rdx,%rax)
	movups	%xmm1, 32(%rdx,%rax)
	movups	%xmm0, 48(%rdx,%rax)
	addq	$64, %rax
	cmpq	%rsi, %rax
	jb	.L148
	jmp	.L142
.L178:
	movdqu	(%rsp), %xmm0
	movups	%xmm0, 8(%rax)
	movdqu	16(%rsp), %xmm0
	movups	%xmm0, 16(%rcx)
	movl	%r14d, %esi
	leaq	32(%rcx,%rsi), %rdx
	leaq	32(%rsp,%rsi), %rsi
	movdqu	-64(%rsi), %xmm0
	movups	%xmm0, -64(%rdx)
	movdqu	-48(%rsi), %xmm0
	movups	%xmm0, -48(%rdx)
	jmp	.L151
.L179:
	movdqu	(%rsp), %xmm0
	movups	%xmm0, 8(%rax)
	movl	%r14d, %edx
	movdqu	-16(%rsp,%rdx), %xmm0
	movups	%xmm0, -16(%rcx,%rdx)
	jmp	.L151
.L180:
	movq	(%rsp), %rdx
	movq	%rdx, 8(%rax)
	movl	%r14d, %edx
	movq	-8(%rsp,%rdx), %rsi
	movq	%rsi, -8(%rcx,%rdx)
	jmp	.L151
.L181:
	movl	(%rsp), %edx
	movl	%edx, 8(%rax)
	movl	%r14d, %edx
	movl	-4(%rsp,%rdx), %esi
	movl	%esi, -4(%rcx,%rdx)
	jmp	.L151
.L182:
	movl	%r14d, %edx
	movzwl	-2(%rsp,%rdx), %esi
	movw	%si, -2(%rcx,%rdx)
	jmp	.L151
.L150:
	movl	%r14d, %edx
	leaq	(%rcx,%rdx), %rsi
	addq	%rsp, %rdx
	movdqu	-64(%rdx), %xmm0
	movups	%xmm0, -64(%rsi)
	movdqu	-48(%rdx), %xmm0
	movups	%xmm0, -48(%rsi)
	movdqu	-32(%rdx), %xmm0
	movups	%xmm0, -32(%rsi)
	movdqu	-16(%rdx), %xmm0
	movups	%xmm0, -16(%rsi)
	leal	-1(%r14), %edx
	cmpl	$64, %edx
	jb	.L151
	andl	$-64, %edx
	movl	$0, %r8d
.L157:
	movl	%r8d, %esi
	movdqu	(%rdi,%rsi), %xmm3
	movdqu	16(%rdi,%rsi), %xmm2
	movdqu	32(%rdi,%rsi), %xmm1
	movdqu	48(%rdi,%rsi), %xmm0
	movups	%xmm3, (%rcx,%rsi)
	movups	%xmm2, 16(%rcx,%rsi)
	movups	%xmm1, 32(%rcx,%rsi)
	movups	%xmm0, 48(%rcx,%rsi)
	addl	$64, %r8d
	cmpl	%edx, %r8d
	jb	.L157
	jmp	.L151
	.cfi_endproc
.LFE43:
	.size	ricemath_arch_geom__message, .-ricemath_arch_geom__message
	.section	.rodata
	.align 8
.LC1:
	.long	1
	.long	11
	.text
	.align 2
	.globl	ricemath_arch_geom__image
	.type	ricemath_arch_geom__image, @function
ricemath_arch_geom__image:
.LFB44:
	.cfi_startproc
	pushq	%rbp
	.cfi_def_cfa_offset 16
	.cfi_offset 6, -16
	movq	%rsp, %rbp
	.cfi_def_cfa_register 6
	pushq	%r13
	pushq	%r12
	pushq	%rbx
	subq	$24, %rsp
	.cfi_offset 13, -24
	.cfi_offset 12, -32
	.cfi_offset 3, -40
	testl	%edi, %edi
	js	.L186
	leaq	-48(%rbp), %rbx
	movq	%rbx, %rsi
	leaq	.LC1(%rip), %rdx
	call	system__img_int__impl__image_integer@PLT
	movl	%eax, %r13d
	testl	%eax, %eax
	movl	$0, %edx
	cmovns	%eax, %edx
	movslq	%edx, %rdx
	leaq	15(%rdx), %rax
	andq	$-16, %rax
	subq	%rax, %rsp
	movq	%rbx, %rsi
	movq	%rsp, %rdi
	call	memcpy@PLT
	testl	%r13d, %r13d
	movl	$1, %r12d
	cmovg	%r13d, %r12d
	movslq	%r12d, %r12
	leaq	10(%r12), %rdi
	andq	$-4, %rdi
	movl	$4, %esi
	call	system__secondary_stack__ss_allocate@PLT
	movq	%rax, %rbx
	movl	$2, (%rax)
	movl	%r13d, 4(%rax)
	leaq	8(%rax), %r13
	leaq	-1(%r12), %rdx
	leaq	1(%rsp), %rsi
	movq	%r13, %rdi
	call	memcpy@PLT
	movq	%rbx, %rdx
	leaq	-24(%rbp), %rsp
	popq	%rbx
	popq	%r12
	popq	%r13
	popq	%rbp
	.cfi_remember_state
	.cfi_def_cfa 7, 8
	ret
.L186:
	.cfi_restore_state
	movl	$35, %esi
	leaq	.LC5(%rip), %rdi
	call	__gnat_rcheck_CE_Invalid_Data@PLT
	.cfi_endproc
.LFE44:
	.size	ricemath_arch_geom__image, .-ricemath_arch_geom__image
	.align 2
	.globl	ricemath_arch_geom__batch_message
	.type	ricemath_arch_geom__batch_message, @function
ricemath_arch_geom__batch_message:
.LFB45:
	.cfi_startproc
	pushq	%r15
	.cfi_def_cfa_offset 16
	.cfi_offset 15, -16
	pushq	%r14
	.cfi_def_cfa_offset 24
	.cfi_offset 14, -24
	pushq	%r13
	.cfi_def_cfa_offset 32
	.cfi_offset 13, -32
	pushq	%r12
	.cfi_def_cfa_offset 40
	.cfi_offset 12, -40
	pushq	%rbp
	.cfi_def_cfa_offset 48
	.cfi_offset 6, -48
	pushq	%rbx
	.cfi_def_cfa_offset 56
	.cfi_offset 3, -56
	subq	$56, %rsp
	.cfi_def_cfa_offset 112
	cmpl	$64, (%rdi)
	ja	.L201
	movq	%rdi, %r14
	movl	72(%rdi), %edi
	testl	%edi, %edi
	js	.L202
	cmpl	$0, 68(%r14)
	js	.L203
	call	ricemath_arch_geom__image
	movq	%rax, 40(%rsp)
	movq	%rdx, %rbx
	movl	68(%r14), %edi
	call	ricemath_arch_geom__image
	movq	%rax, 32(%rsp)
	movl	(%r14), %r15d
	testl	%r15d, %r15d
	movl	$0, %r13d
	cmovns	%r15d, %r13d
	leal	2(%r13), %esi
	movl	%esi, 16(%rsp)
	movl	4(%rbx), %ecx
	movl	(%rbx), %eax
	movl	%ecx, %ebx
	subl	%eax, %ebx
	addl	$1, %ebx
	cmpl	%eax, %ecx
	movl	$0, %eax
	cmovl	%eax, %ebx
	addl	%esi, %ebx
	leal	4(%rbx), %esi
	movl	%esi, 20(%rsp)
	movl	4(%rdx), %ecx
	movl	(%rdx), %eax
	movl	%ecx, %r12d
	subl	%eax, %r12d
	addl	$1, %r12d
	cmpl	%eax, %ecx
	movl	$0, %eax
	cmovl	%eax, %r12d
	addl	%esi, %r12d
	movslq	%r12d, %rax
	movq	%rax, 8(%rsp)
	leaq	11(%rax), %rdi
	andq	$-4, %rdi
	movl	$4, %esi
	call	system__secondary_stack__ss_allocate@PLT
	movq	%rax, %rbp
	movl	$1, (%rax)
	movl	%r12d, 4(%rax)
	leaq	8(%rax), %rdi
	movq	%rdi, 24(%rsp)
	testl	%r15d, %r15d
	jg	.L204
.L193:
	leal	1(%r13), %eax
	cltq
	movw	$8250, 7(%rbp,%rax)
	movl	$0, %edx
	leal	3(%r13), %ecx
	movslq	%ecx, %rcx
	movl	$1, %eax
	subq	%rcx, %rax
	movslq	%ebx, %rcx
	addq	%rcx, %rax
	cmpl	%ebx, 16(%rsp)
	cmovl	%rax, %rdx
	leaq	8(%rbp), %r14
	movslq	%r13d, %r13
	leaq	10(%rbp,%r13), %rdi
	movq	40(%rsp), %rsi
	call	memcpy@PLT
	leal	1(%rbx), %eax
	cltq
	movl	$540877088, 7(%rbp,%rax)
	movl	$0, %edx
	leal	5(%rbx), %ecx
	movslq	%ecx, %rcx
	movq	8(%rsp), %rax
	subq	%rcx, %rax
	leaq	1(%rax), %rax
	cmpl	%r12d, 20(%rsp)
	cmovl	%rax, %rdx
	movslq	%ebx, %rbx
	leaq	4(%r14,%rbx), %rdi
	movq	32(%rsp), %rsi
	call	memcpy@PLT
	movq	24(%rsp), %rax
	movq	%rbp, %rdx
	addq	$56, %rsp
	.cfi_remember_state
	.cfi_def_cfa_offset 56
	popq	%rbx
	.cfi_def_cfa_offset 48
	popq	%rbp
	.cfi_def_cfa_offset 40
	popq	%r12
	.cfi_def_cfa_offset 32
	popq	%r13
	.cfi_def_cfa_offset 24
	popq	%r14
	.cfi_def_cfa_offset 16
	popq	%r15
	.cfi_def_cfa_offset 8
	ret
.L201:
	.cfi_restore_state
	movl	$45, %esi
	leaq	.LC5(%rip), %rdi
	call	__gnat_rcheck_CE_Invalid_Data@PLT
.L202:
	movl	$47, %esi
	leaq	.LC5(%rip), %rdi
	call	__gnat_rcheck_CE_Invalid_Data@PLT
.L203:
	movl	$49, %esi
	leaq	.LC5(%rip), %rdi
	call	__gnat_rcheck_CE_Invalid_Data@PLT
.L204:
	movslq	%r13d, %rdx
	leaq	4(%r14), %rsi
	call	memmove@PLT
	jmp	.L193
	.cfi_endproc
.LFE45:
	.size	ricemath_arch_geom__batch_message, .-ricemath_arch_geom__batch_message
	.globl	ricemath_arch_geom__not_finite_error
	.section	.rodata
	.align 4
	.type	ricemath_arch_geom__not_finite_error, @object
	.size	ricemath_arch_geom__not_finite_error, 4
ricemath_arch_geom__not_finite_error:
	.byte	2
	.zero	3
	.globl	ricemath_arch_geom__no_error
	.align 4
	.type	ricemath_arch_geom__no_error, @object
	.size	ricemath_arch_geom__no_error, 4
ricemath_arch_geom__no_error:
	.zero	4
	.globl	ricemath_arch_geom__status_kindN
	.align 4
	.type	ricemath_arch_geom__status_kindN, @object
	.size	ricemath_arch_geom__status_kindN, 4
ricemath_arch_geom__status_kindN:
	.byte	1
	.byte	3
	.byte	16
	.byte	26
	.globl	ricemath_arch_geom__status_kindS
	.align 16
	.type	ricemath_arch_geom__status_kindS, @object
	.size	ricemath_arch_geom__status_kindS, 25
ricemath_arch_geom__status_kindS:
	.ascii	"OKINVALID_INPUTNOT_FINITE"
	.globl	ricemath_arch_geom__version
	.align 8
	.type	ricemath_arch_geom__version, @object
	.size	ricemath_arch_geom__version, 8
ricemath_arch_geom__version:
	.ascii	"0.1.1"
	.zero	3
	.globl	ricemath_arch_geom_E
	.data
	.align 2
	.type	ricemath_arch_geom_E, @object
	.size	ricemath_arch_geom_E, 2
ricemath_arch_geom_E:
	.zero	2
	.ident	"GCC: (GNAT-FSF-builds) 16.1.0"
	.section	.note.GNU-stack,"",@progbits
